import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, delay, http } from "msw";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaCriarRoadmap } from "./PaginaCriarRoadmap";

const API = "http://api.teste";
const FASE = { id: "f1", order: 1, title: "Base", objective: "Aprender", topics: [], estimatedWeeks: 4, status: "proposed" };
const ROADMAP = { id: "r1", currentRole: "Dev Pleno", targetRole: "Tech Lead", status: "draft", phases: [FASE, { ...FASE, id: "f2", order: 2 }] };

type Envio = { corpo: unknown; chave: string | null };
let envios: Envio[];

function responderGeracao(responder: () => Response | Promise<Response>) {
    servidorMsw.use(
        http.post(`${API}/roadmaps`, async ({ request }) => {
            envios.push({ corpo: await request.json(), chave: request.headers.get("Idempotency-Key") });
            return responder();
        }),
    );
}

function comChave(config: object | null) {
    const erro = { error: { code: "ai_config_not_found", message: "Nenhuma chave de IA configurada." } };
    servidorMsw.use(http.get(`${API}/ai-config`, () => (config ? HttpResponse.json(config) : HttpResponse.json(erro, { status: 404 }))));
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    return render(
        <QueryClientProvider client={queryClient}>
            <MemoryRouter>
                <PaginaCriarRoadmap />
                <RegiaoToasts />
            </MemoryRouter>
        </QueryClientProvider>,
    );
}

async function responder(rotulo: RegExp, resposta: string) {
    await userEvent.type(await screen.findByLabelText(rotulo), `${resposta}{Enter}`);
}

async function responderCargos() {
    await responder(/^Seu cargo hoje/, "Dev Pleno");
    await responder(/^Cargo que você quer/, "Tech Lead");
}

function clicar(nome: string) {
    return userEvent.click(screen.getByRole("button", { name: nome }));
}

beforeEach(() => {
    envios = [];
    localStorage.clear();
    servidorMsw.use(http.get(`${API}/auth/me`, () => HttpResponse.json({ id: "u1", email: "ana@example.com" })));
    comChave({ provider: "xai", model: null, baseUrl: null, maskedKey: "xai-••••7f3a", status: "valid", lastTestedAt: null });
});

describe("PaginaCriarRoadmap", () => {
    it("volta de onde parou depois de sair da conversa", async () => {
        const primeira = renderizar();
        await responder(/^Seu cargo hoje/, "Dev Pleno");
        primeira.unmount();
        renderizar();

        expect(await screen.findByLabelText(/^Cargo que você quer/)).toBeInTheDocument();
        expect(screen.getByText("Dev Pleno")).toBeInTheDocument();
    });

    it("apaga as respostas quando o roadmap é criado", async () => {
        responderGeracao(() => HttpResponse.json(ROADMAP, { status: 201 }));
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");
        await screen.findByText(/Seu rascunho está pronto/);

        expect(localStorage.getItem("roadmap:conversa:u1")).toBeNull();
    });

    it("pergunta o cargo atual, depois o cargo-alvo, e gera sem detalhes", async () => {
        responderGeracao(() => HttpResponse.json(ROADMAP, { status: 201 }));
        renderizar();

        expect(await screen.findByLabelText(/^Seu cargo hoje/)).toBeInTheDocument();
        expect(screen.queryByLabelText(/^Cargo que você quer/)).not.toBeInTheDocument();
        await responderCargos();
        await clicar("Criar o roadmap agora");

        await screen.findByText(/Seu rascunho está pronto/);
        expect(screen.getByRole("status")).toHaveTextContent("2 fases em 8 semanas");
        expect(screen.getByRole("region", { name: "Avisos" })).toHaveTextContent("Roadmap criado");
        expect(screen.getByRole("link", { name: "Ver roadmap" })).toHaveAttribute("href", "/roadmap/r1");
        expect(screen.getByRole("link", { name: "Ver o meu roadmap" })).toHaveAttribute("href", "/roadmap/r1");
        expect(envios).toEqual([{ corpo: { currentRole: "Dev Pleno", targetRole: "Tech Lead" }, chave: expect.stringMatching(/^[0-9a-f-]{36}$/) }]);
    });

    it("repete a pergunta quando o cargo-alvo está vazio, sem chamar a API", async () => {
        renderizar();
        await responder(/^Seu cargo hoje/, "Dev Pleno");
        await clicar("Enviar");

        expect(screen.getByRole("alert")).toHaveTextContent("Informe o cargo-alvo.");
        expect(screen.getByLabelText(/^Cargo que você quer/)).toBeInvalid();
        expect(envios).toHaveLength(0);
    });

    it("valida os detalhes e envia só o que foi preenchido", async () => {
        responderGeracao(() => HttpResponse.json(ROADMAP, { status: 201 }));
        renderizar();
        await responderCargos();
        await clicar("Detalhar");
        await userEvent.type(screen.getByLabelText(/^Horas por semana/), "80");
        await clicar("Criar o roadmap");

        expect(screen.getByText("Use um número de 1 a 60.")).toBeInTheDocument();
        expect(envios).toHaveLength(0);

        await userEvent.clear(screen.getByLabelText(/^Horas por semana/));
        await userEvent.type(screen.getByLabelText(/^Horas por semana/), "6");
        await userEvent.click(screen.getByRole("spinbutton", { name: /^dia/ }));
        await userEvent.keyboard("31122999");
        await clicar("Criar o roadmap");
        await screen.findByText(/Seu rascunho está pronto/);
        expect(envios[0].corpo).toEqual({ currentRole: "Dev Pleno", targetRole: "Tech Lead", weeklyHours: 6, targetDate: "2999-12-31" });
    });

    it("depois de uma falha, tenta de novo com as mesmas respostas e a mesma chave", async () => {
        const erro = { error: { code: "timeout", message: "O provedor não respondeu a tempo" } };
        responderGeracao(() => (envios.length === 1 ? HttpResponse.json(erro, { status: 422 }) : HttpResponse.json(ROADMAP, { status: 201 })));
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");

        expect(await screen.findByRole("alert")).toHaveTextContent("O provedor não respondeu a tempo");
        await clicar("Tentar novamente");

        await screen.findByText(/Seu rascunho está pronto/);
        expect(envios[1]).toEqual(envios[0]);
    });

    it("cancelar mantém os detalhes, e a nova tentativa usa outra chave", async () => {
        responderGeracao(async () => {
            await delay("infinite");
            return HttpResponse.json(ROADMAP);
        });
        renderizar();
        await responderCargos();
        await clicar("Detalhar");
        await userEvent.type(screen.getByLabelText(/^Stack/), "Java");
        await clicar("Criar o roadmap");
        expect(await screen.findByText("Montando o seu roadmap")).toBeInTheDocument();
        await clicar("Cancelar");

        expect(screen.getByLabelText(/^Stack/)).toHaveValue("Java");
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
        await clicar("Criar o roadmap");
        await screen.findByText("Montando o seu roadmap");
        await expect.poll(() => envios.length).toBe(2);
        expect(envios[1].corpo).toEqual(envios[0].corpo);
        expect(envios[1].chave).not.toBe(envios[0].chave);
    });

    it("mudar as respostas volta à primeira pergunta com o que foi escrito", async () => {
        const erro = { error: { code: "generation_failed", message: "Não foi possível gerar o roadmap. Tente novamente." } };
        responderGeracao(() => HttpResponse.json(erro, { status: 422 }));
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");
        await screen.findByRole("alert");
        await clicar("Mudar as respostas");

        expect(screen.getByLabelText(/^Seu cargo hoje/)).toHaveValue("Dev Pleno");
    });

    it("sem chave, responde a conversa inteira e a chave só é pedida ao gerar", async () => {
        comChave(null);
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");

        expect(screen.getByText(/falta a sua chave de IA/)).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Conectar a chave de IA" })).toHaveFocus();
        expect(envios).toHaveLength(0);
    });

    it("com a chave inválida, também pede a chave", async () => {
        comChave({ provider: "xai", model: null, baseUrl: null, maskedKey: "xai-••••7f3a", status: "invalid", lastTestedAt: null });
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");

        expect(screen.getByText(/falta a sua chave de IA/)).toBeInTheDocument();
    });

    it("depois de salvar a chave, monta o roadmap com as respostas dadas", async () => {
        comChave(null);
        const config = { provider: "anthropic", model: null, baseUrl: null, maskedKey: "sk-ant-••••7f3a", status: "valid", lastTestedAt: null };
        servidorMsw.use(
            http.put(`${API}/ai-config`, () => {
                comChave(config);
                return HttpResponse.json(config);
            }),
        );
        responderGeracao(() => HttpResponse.json(ROADMAP, { status: 201 }));
        renderizar();
        await responderCargos();
        await clicar("Criar o roadmap agora");
        await clicar("Conectar a chave de IA");
        await userEvent.type(screen.getByLabelText(/^Chave de API/), "sk-ant-FALSA");
        await clicar("Testar e salvar");

        expect(envios).toHaveLength(0);
        await userEvent.click(await screen.findByRole("button", { name: "Montar o roadmap" }));

        await screen.findByText(/Seu rascunho está pronto/);
        expect(envios[0].corpo).toEqual({ currentRole: "Dev Pleno", targetRole: "Tech Lead" });
    });
});
