import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, delay, http } from "msw";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { Fase, Roadmap, StatusFase } from "../tipos";
import { TrilhaDoRoadmap } from "./TrilhaDoRoadmap";

const ROTA = "http://api.teste/roadmaps/r1";
let roadmap: Roadmap;
let pedidos: { corpo: unknown; chave: string | null }[];

function montarFase(ordem: number, status: StatusFase): Fase {
    return {
        id: `f${ordem}`,
        order: ordem,
        title: `Título ${ordem}`,
        objective: "",
        topics: [],
        estimatedWeeks: 4,
        status,
        updatedAt: "v1",
        tasks: [],
        skills: [],
    };
}

function responder(resposta: () => Response | Promise<Response>) {
    servidorMsw.use(
        http.post(`${ROTA}/phases/f1/regenerate`, async ({ request }) => {
            pedidos.push({ corpo: await request.json(), chave: request.headers.get("Idempotency-Key") });
            return resposta();
        }),
    );
}

function trocarFase() {
    const [primeira, ...outras] = roadmap.phases;
    roadmap = { ...roadmap, phases: [{ ...primeira, title: "Versão nova", status: "proposed" }, ...outras] };
    return HttpResponse.json(roadmap);
}

function falhar(status: number, code: string) {
    return HttpResponse.json({ error: { code, message: "Não deu certo." } }, { status });
}

async function abrirPedido(status: StatusFase, instrucao: string) {
    roadmap = {
        id: "r1",
        currentRole: "Pleno",
        targetRole: "Tech Lead",
        status: "draft",
        phases: [montarFase(1, status), montarFase(2, "proposed")],
    };
    render(
        <QueryClientProvider client={new QueryClient()}>
            <MemoryRouter>
                <TrilhaDoRoadmap roadmapId="r1" />
                <RegiaoToasts />
            </MemoryRouter>
        </QueryClientProvider>,
    );
    await userEvent.click(await screen.findByRole("button", { name: "Pedir outra versão da fase 1" }));
    expect(campo()).toHaveFocus();
    await userEvent.type(campo(), instrucao);
}

function campo() {
    return screen.getByRole("textbox", { name: /O que você quer diferente/ });
}

function clicar(nome: string) {
    return userEvent.click(screen.getByRole("button", { name: nome }));
}

beforeEach(() => {
    pedidos = [];
    servidorMsw.use(http.get(ROTA, () => HttpResponse.json(roadmap)));
});

describe("PedidoDeOutraVersao (RF-04)", () => {
    it("avisa que as edições são substituídas e troca só a fase pedida (CA-04.3, CA-04.4)", async () => {
        await abrirPedido("rejected", "mais prática");
        responder(trocarFase);
        expect(screen.getByText(/O que você editou nela também é substituído/)).toBeInTheDocument();

        await clicar("Gerar outra versão");

        expect(await screen.findByRole("heading", { name: "Versão nova" })).toHaveFocus();
        expect(screen.getByRole("heading", { name: "Título 2" })).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Aceitar fase 1" })).toBeInTheDocument();
        expect(screen.getByText("Nova versão da fase 1 pronta")).toBeInTheDocument();
        expect(pedidos[0].corpo).toEqual({ instructions: "mais prática" });
    });

    it("numa falha, guarda o texto e só repete a chave se o pedido for o mesmo (CA-RF04.4, CA-RF04.5)", async () => {
        await abrirPedido("proposed", "mais prática");
        responder(() => falhar(422, "invalid_key"));
        await clicar("Gerar outra versão");
        expect(await screen.findByRole("alert")).toHaveTextContent("A fase continua como estava. Não deu certo.");
        expect(screen.getByRole("link", { name: "Ver a chave de IA" })).toHaveAttribute("href", "/configuracoes/ia");
        expect(campo()).toHaveValue("mais prática");

        await clicar("Tentar novamente");
        await expect.poll(() => pedidos.length).toBe(2);
        await screen.findByRole("alert");
        await userEvent.type(campo(), " ainda");
        await clicar("Tentar novamente");
        await expect.poll(() => pedidos.length).toBe(3);

        expect(pedidos[1].chave).toBe(pedidos[0].chave);
        expect(pedidos[2].chave).not.toBe(pedidos[0].chave);
    });

    it("cancela a geração sem perder o texto nem mudar a fase (CA-RF04.4)", async () => {
        await abrirPedido("proposed", "mais prática");
        responder(async () => {
            await delay("infinite");
            return trocarFase();
        });
        await clicar("Gerar outra versão");
        expect(await screen.findByText(/^Gerando a nova versão/)).toBeInTheDocument();

        await clicar("Cancelar a geração");
        expect(campo()).toHaveValue("mais prática");
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
        await clicar("Voltar");
        expect(screen.getByRole("heading", { name: "Título 1" })).toHaveFocus();
    });
});
