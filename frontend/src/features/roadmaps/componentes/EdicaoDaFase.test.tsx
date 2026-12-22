import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { ConteudoFase, Fase, Roadmap } from "../tipos";
import { TrilhaDoRoadmap } from "./TrilhaDoRoadmap";

const ROTA = "http://api.teste/roadmaps/r1";
let fase: Fase;
let corpos: (ConteudoFase & { updatedAt: string })[];

function montarRoadmap(): Roadmap {
    return { id: "r1", currentRole: "Pleno", targetRole: "Tech Lead", status: "draft", phases: [fase] };
}

// O rótulo do `Input` traz um asterisco escondido por CSS.
function campo(nome: string) {
    return screen.getByRole("textbox", { name: new RegExp(`^${nome}`) });
}

function clicar(nome: string) {
    return userEvent.click(screen.getByRole("button", { name: nome }));
}

beforeEach(async () => {
    corpos = [];
    fase = {
        id: "f1",
        order: 1,
        title: "Fundamentos",
        objective: "Entender o papel.",
        topics: ["Papel"],
        estimatedWeeks: 8,
        status: "proposed",
        updatedAt: "v1",
        tasks: [
            { id: "t1", title: "Curso de Kubernetes", type: "study", isRequired: true, status: "todo" },
            { id: "t2", title: "Conduzir uma retro", type: "practice", isRequired: true, status: "todo" },
        ],
        skills: [{ id: "s1", name: "Planejar", kind: "hard", category: null, taskIds: ["t2"] }],
    };
    servidorMsw.use(
        http.get(ROTA, () => HttpResponse.json(montarRoadmap())),
        http.put(`${ROTA}/phases/f1`, async ({ request }) => {
            const corpo = (await request.json()) as ConteudoFase & { updatedAt: string };
            corpos.push(corpo);
            if (corpo.updatedAt !== fase.updatedAt) {
                return HttpResponse.json({ error: { code: "phase_changed", message: "Esta fase mudou em outra aba." } }, { status: 409 });
            }
            fase = { ...fase, title: corpo.title, updatedAt: `${fase.updatedAt}+` };
            return HttpResponse.json(montarRoadmap());
        }),
    );
    render(
        <QueryClientProvider client={new QueryClient()}>
            <MemoryRouter>
                <TrilhaDoRoadmap roadmapId="r1" />
                <RegiaoToasts />
            </MemoryRouter>
        </QueryClientProvider>,
    );
    await userEvent.click(await screen.findByRole("button", { name: "Editar fase 1" }));
});

describe("EdicaoDaFase (RF-04)", () => {
    it("salva o título, remove e adiciona tarefas (CA-04.3)", async () => {
        expect(campo("Título")).toHaveFocus();
        await userEvent.clear(campo("Título"));
        await userEvent.type(campo("Título"), "Liderança técnica");
        await clicar("Remover tarefa 1");
        await clicar("Adicionar tarefa");
        await expect.poll(() => document.activeElement).toBe(campo("Tarefa 2"));
        await userEvent.type(campo("Tarefa 2"), "Escrever um ADR");
        await clicar("Salvar");

        expect(await screen.findByText("Fase atualizada")).toBeInTheDocument();
        await expect.poll(() => document.activeElement).toBe(screen.getByRole("heading", { name: "Liderança técnica" }));
        expect(corpos[0].updatedAt).toBe("v1");
        expect(corpos[0].tasks.map((tarefa) => tarefa.title)).toEqual(["Conduzir uma retro", "Escrever um ADR"]);
        expect(corpos[0].skills[0].tasks).toEqual([0]);
    });

    it("aponta o que falta e não envia", async () => {
        await userEvent.clear(campo("Título"));
        await clicar("Remover tópico 1");
        await clicar("Salvar");

        expect(screen.getByText("Escreva o título da fase.")).toBeInTheDocument();
        expect(screen.getByRole("group", { name: "Tópicos" })).toHaveAccessibleDescription("Deixe pelo menos 1 tópico.");
        await expect.poll(() => document.activeElement).toBe(campo("Título"));
        expect(corpos).toEqual([]);
    });

    it("se a fase mudou em outra aba, mostra a versão salva e mantém o que foi digitado (CA-RF04.3)", async () => {
        fase = { ...fase, title: "Título da outra aba", updatedAt: "v2" };
        await userEvent.type(campo("Título"), " e liderança");
        await clicar("Salvar");

        expect(await screen.findByRole("alert")).toHaveTextContent("Esta fase mudou em outra aba.");
        expect(await screen.findByText("Título da outra aba")).toBeInTheDocument();
        expect(campo("Título")).toHaveValue("Fundamentos e liderança");

        await clicar("Salvar a minha versão");
        expect(await screen.findByRole("heading", { name: "Fundamentos e liderança" })).toBeInTheDocument();
        expect(corpos.map((corpo) => corpo.updatedAt)).toEqual(["v1", "v2"]);
    });
});
