import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { ConteudoFase, Fase, Roadmap, StatusFase, StatusTarefa } from "../tipos";
import { TrilhaDoRoadmap } from "./TrilhaDoRoadmap";

const ROTA = "http://api.teste/roadmaps/r1";
let roadmap: Roadmap;
let corpos: unknown[];

function montarFase(ordem: number, status: StatusFase): Fase {
    const tasks = [
        { id: `obrigatoria-${ordem}`, title: "Conduzir uma retro", type: "study", isRequired: true, status: "todo" as StatusTarefa },
        { id: `opcional-${ordem}`, title: "Ler um livro", type: "study", isRequired: false, status: "todo" as StatusTarefa },
    ];
    return {
        id: `f${ordem}`,
        order: ordem,
        title: `Título ${ordem}`,
        objective: "",
        topics: [],
        estimatedWeeks: 4,
        status,
        updatedAt: "v1",
        tasks,
        skills: [],
    };
}

function erro(status: number, code: string, message: string) {
    return HttpResponse.json({ error: { code, message } }, { status });
}

async function abrir(status: Roadmap["status"], ...fases: StatusFase[]) {
    roadmap = { id: "r1", currentRole: "Pleno", targetRole: "Tech Lead", status, phases: fases.map((item, indice) => montarFase(indice + 1, item)) };
    render(
        <QueryClientProvider client={new QueryClient()}>
            <MemoryRouter>
                <TrilhaDoRoadmap roadmapId="r1" />
                <RegiaoToasts />
            </MemoryRouter>
        </QueryClientProvider>,
    );
    await screen.findByRole("heading", { level: 1 });
}

function naFase(ordem: number) {
    return within(screen.getAllByRole("article")[ordem - 1]);
}

function clicar(nome: string) {
    return userEvent.click(screen.getByRole("button", { name: nome }));
}

beforeEach(() => {
    corpos = [];
    servidorMsw.use(
        http.get(ROTA, () => HttpResponse.json(roadmap)),
        http.post(`${ROTA}/phases/:id/accept`, async ({ request, params }) => {
            corpos.push(await request.json());
            const phases = roadmap.phases.map((fase) => (fase.id === params.id ? { ...fase, status: "accepted" as const } : fase));
            roadmap = { ...roadmap, status: "active", phases };
            return HttpResponse.json(roadmap);
        }),
        http.put(`${ROTA}/tasks/:id/status`, async ({ request, params }) => {
            const { status } = (await request.json()) as { status: StatusTarefa };
            corpos.push(status);
            const [fase, ...outras] = roadmap.phases;
            const tasks = fase.tasks.map((tarefa) => (tarefa.id === params.id ? { ...tarefa, status } : tarefa));
            roadmap = { ...roadmap, phases: [{ ...fase, status: "in_progress", tasks }, ...outras] };
            return HttpResponse.json(roadmap);
        }),
    );
});

describe("TrilhaDoRoadmap (RF-04)", () => {
    it("aceita só a primeira fase, e depois libera a seguinte (CA-04.1, CA-04.5)", async () => {
        await abrir("draft", "proposed", "proposed");
        expect(naFase(2).getByText("Para aceitar esta fase, aceite antes a fase 1.")).toBeInTheDocument();
        expect(naFase(1).queryByRole("checkbox")).not.toBeInTheDocument();

        await clicar("Aceitar fase 1");

        expect(await naFase(1).findByText(/^Aceita/)).toBeInTheDocument();
        expect(naFase(2).getByRole("button", { name: "Aceitar fase 2" })).toBeInTheDocument();
        expect(naFase(1).getByRole("heading", { name: "Título 1" })).toHaveFocus();
        expect(corpos).toEqual([{ archiveActive: false }]);
    });

    it("com outro roadmap ativo, só arquiva depois de a pessoa confirmar", async () => {
        await abrir("draft", "proposed");
        servidorMsw.use(http.post(`${ROTA}/phases/f1/accept`, () => erro(409, "active_roadmap_exists", "Já existe."), { once: true }));
        await clicar("Aceitar fase 1");
        expect(await screen.findByRole("heading", { name: "Você já tem um roadmap ativo" })).toHaveFocus();
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
        await clicar("Cancelar");
        expect(corpos).toEqual([]);

        servidorMsw.use(http.post(`${ROTA}/phases/f1/accept`, () => erro(409, "active_roadmap_exists", "Já existe."), { once: true }));
        await clicar("Aceitar fase 1");
        await userEvent.click(await screen.findByRole("button", { name: "Arquivar o outro e aceitar" }));

        expect(await naFase(1).findByText(/^Aceita/)).toBeInTheDocument();
        expect(corpos).toEqual([{ archiveActive: true }]);
    });

    it("marca, dispensa e reabre tarefas, e só então deixa concluir a fase", async () => {
        await abrir("active", "accepted");
        servidorMsw.use(
            http.post(`${ROTA}/phases/f1/complete`, () => {
                roadmap = { ...roadmap, status: "completed", phases: [{ ...roadmap.phases[0], status: "completed" }] };
                return HttpResponse.json(roadmap);
            }),
        );
        expect(screen.getByText("Para concluir a fase, falta 1 tarefa obrigatória.")).toBeInTheDocument();

        await userEvent.click(screen.getByRole("checkbox", { name: "Conduzir uma retro" }));
        await clicar("Dispensar: Ler um livro");
        expect(await screen.findByText("1 de 2 tarefas, 1 dispensada")).toBeInTheDocument();
        await clicar("Retomar: Ler um livro");
        expect(await screen.findByText("1 de 2 tarefas")).toBeInTheDocument();
        await expect.poll(() => corpos).toEqual(["done", "skipped", "todo"]);

        await clicar("Concluir fase 1");
        expect(await naFase(1).findByText(/^Concluída/)).toBeInTheDocument();
        expect(screen.queryByRole("checkbox")).not.toBeInTheDocument();
    });

    it("numa falha, desmarca a tarefa e oferece tentar de novo (CA-17.3)", async () => {
        await abrir("active", "accepted");
        servidorMsw.use(http.put(`${ROTA}/tasks/obrigatoria-1/status`, () => erro(500, "internal_error", "Algo deu errado."), { once: true }));
        const caixa = screen.getByRole("checkbox", { name: "Conduzir uma retro" });
        await userEvent.click(caixa);

        expect(await screen.findByRole("alert")).toHaveTextContent("A tarefa não foi salva");
        await expect.poll(() => (caixa as HTMLInputElement).checked).toBe(false);
        await clicar("Tentar de novo");
        await expect.poll(() => corpos).toEqual(["done"]);
        expect(caixa).toBeChecked();
    });

    it("rejeita a fase, trava a seguinte e aceita uma escrita do zero (CA-04.5)", async () => {
        await abrir("draft", "proposed", "proposed");
        servidorMsw.use(
            http.post(`${ROTA}/phases/f1/reject`, () => {
                roadmap = { ...roadmap, phases: [{ ...roadmap.phases[0], status: "rejected" }, roadmap.phases[1]] };
                return HttpResponse.json(roadmap);
            }),
            http.put(`${ROTA}/phases/f1/manual`, async ({ request }) => {
                const corpo = (await request.json()) as ConteudoFase;
                corpos.push(corpo);
                roadmap = { ...roadmap, phases: [{ ...roadmap.phases[0], title: corpo.title, status: "proposed" }, roadmap.phases[1]] };
                return HttpResponse.json(roadmap);
            }),
        );
        await clicar("Rejeitar fase 1");
        expect(await naFase(1).findByText(/^Rejeitada/)).toBeInTheDocument();
        expect(naFase(2).getByText("Para aceitar esta fase, aceite antes a fase 1.")).toBeInTheDocument();

        await clicar("Escrever fase 1 do zero");
        for (const [campo, texto] of [
            ["Título", "Minha fase"],
            ["Objetivo", "Meu"],
            ["Tarefa 1", "Ler"],
            ["Tópico 1", "Time"],
            ["Skill 1", "Rust"],
        ]) {
            await userEvent.type(screen.getByRole("textbox", { name: new RegExp(`^${campo}`) }), texto);
        }
        await clicar("Salvar");

        expect(await screen.findByRole("heading", { name: "Minha fase" })).toHaveFocus();
        expect(corpos).toEqual([expect.objectContaining({ title: "Minha fase", topics: ["Time"], estimatedWeeks: null })]);
        expect(naFase(1).getByRole("button", { name: "Aceitar fase 1" })).toBeInTheDocument();
    });

    it("muda a ordem só das fases ainda não aceitas", async () => {
        await abrir("active", "accepted", "proposed", "proposed");
        servidorMsw.use(
            http.put(`${ROTA}/phases/order`, async ({ request }) => {
                corpos.push(await request.json());
                const [primeira, segunda, terceira] = roadmap.phases;
                roadmap = { ...roadmap, phases: [primeira, { ...terceira, order: 2 }, { ...segunda, order: 3 }] };
                return HttpResponse.json(roadmap);
            }),
        );
        expect(screen.queryByRole("button", { name: /Mover fase 1/ })).not.toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Mover fase 2 para cima" })).not.toBeInTheDocument();

        await clicar("Mover fase 3 para cima");

        await expect.poll(() => document.activeElement).toBe(naFase(2).getByRole("heading", { name: "Título 3" }));
        expect(corpos).toEqual([{ phaseIds: ["f3", "f2"] }]);
    });

    it("roadmap arquivado é só para leitura", async () => {
        await abrir("archived", "accepted", "proposed");

        expect(screen.queryByRole("checkbox")).not.toBeInTheDocument();
        expect(screen.queryByRole("button", { name: /fase/i })).not.toBeInTheDocument();
    });
});
