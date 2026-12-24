import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { limparToasts } from "@/compartilhado/toasts/fila-toasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { Bloqueio, ResumoBloqueios } from "../tipos";
import { PaginaBloqueios } from "./PaginaBloqueios";

const API = "http://api.teste";
const SUGESTAO = "Ensaiar a conversa com alguém";

let tarefaId: string | null;
let podeRemover: boolean;
let status: Bloqueio["status"];
let chaves: (string | null)[];
let corpos: unknown[];

function bloqueio(): Bloqueio {
    return {
        id: "b1",
        severity: "high",
        status,
        summary: "O feedback vem sendo adiado.",
        origin: { type: "task", id: "t1", name: "Dar feedback" },
        evidences: [],
        suggestions: [{ text: SUGESTAO, taskId: tarefaId, removable: tarefaId !== null && podeRemover }],
        detectedAt: "2026-03-06T12:00:00Z",
        resolvedAt: null,
    };
}

function comResumo(currentPhaseTasks: number) {
    const resumo: ResumoBloqueios = {
        openTotal: 1,
        resolvedTotal: 0,
        periodDays: 14,
        notesInPeriod: 5,
        currentPhaseTasks,
        unavailableReason: null,
    };
    servidorMsw.use(http.get(`${API}/blockers/summary`, () => HttpResponse.json(resumo)));
}

/** A primeira chamada falha com o erro dado; as demais adicionam. */
function comAdicao(falha?: { status: number; code: string; message: string }) {
    servidorMsw.use(
        http.post(`${API}/blockers/b1/tasks`, async ({ request }) => {
            chaves.push(request.headers.get("Idempotency-Key"));
            corpos.push(await request.json());
            if (falha && chaves.length === 1) {
                return HttpResponse.json({ error: falha }, { status: falha.status });
            }
            tarefaId = "t9";
            return HttpResponse.json({ id: tarefaId }, { status: 201 });
        }),
    );
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter([{ path: "/", element: <PaginaBloqueios /> }])} />
            <RegiaoToasts />
        </QueryClientProvider>,
    );
}

function botao(nome: string) {
    return screen.findByRole("button", { name: nome });
}

beforeEach(() => {
    tarefaId = null;
    podeRemover = true;
    status = "open";
    chaves = [];
    corpos = [];
    comResumo(4);
    servidorMsw.use(http.get(`${API}/blockers`, () => HttpResponse.json({ items: [bloqueio()], page: 1, pageSize: 20, totalItems: 1, totalPages: 1 })));
});

afterEach(limparToasts);

describe("adicionar sugestão às tarefas", () => {
    it("adiciona sem resolver o bloqueio nem analisar, e desfaz", async () => {
        comAdicao();
        servidorMsw.use(
            http.delete(`${API}/blockers/b1/tasks/t9`, () => {
                tarefaId = null;
                return new HttpResponse(null, { status: 204 });
            }),
        );
        renderizar();
        await userEvent.click(await botao("Adicionar às tarefas"));

        expect(await screen.findByText("Está nas tarefas")).toBeInTheDocument();
        expect(screen.getByText("Tarefa adicionada")).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Marcar como resolvido" })).toBeInTheDocument();
        expect(corpos).toEqual([{ suggestion: SUGESTAO }]);

        const desfazer = await botao("Desfazer");
        expect(desfazer).toHaveFocus();
        await userEvent.click(desfazer);
        await userEvent.click(await botao("Adicionar às tarefas"));

        await waitFor(() => expect(chaves).toHaveLength(2));
        expect(chaves[1]).not.toBe(chaves[0]);
    });

    it("na falha, tenta de novo com a mesma chave", async () => {
        comAdicao({ status: 500, code: "internal_error", message: "Falhou." });
        renderizar();
        await userEvent.click(await botao("Adicionar às tarefas"));
        await userEvent.click(await botao("Tentar de novo"));

        expect(await screen.findByText("Está nas tarefas")).toBeInTheDocument();
        expect(chaves[1]).toBe(chaves[0]);
    });

    it.each([
        ["phase_full", 15, "A fase atual já tem 15 tarefas, o máximo."],
        ["no_current_phase", 0, "Sem fase atual no roadmap, não dá para adicionar tarefas."],
    ])("no 422 %s desativa a ação e explica", async (code, tarefas, explicacao) => {
        comAdicao({ status: 422, code, message: "Não dá para adicionar." });
        renderizar();
        const adicionar = await botao("Adicionar às tarefas");
        comResumo(tarefas);
        await userEvent.click(adicionar);

        expect(await screen.findByText(explicacao)).toBeInTheDocument();
        expect(adicionar).toBeDisabled();
        expect(screen.getByText("A tarefa não foi adicionada")).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Tentar de novo" })).not.toBeInTheDocument();
    });

    it("quando a tarefa passa a estar em uso, avisa e tira o Desfazer", async () => {
        tarefaId = "t9";
        const message = "A tarefa já foi usada.";
        servidorMsw.use(
            http.delete(`${API}/blockers/b1/tasks/t9`, () => {
                podeRemover = false;
                return HttpResponse.json({ error: { code: "task_in_use", message } }, { status: 409 });
            }),
        );
        renderizar();
        await userEvent.click(await botao("Desfazer"));

        expect(await screen.findByText(message)).toBeInTheDocument();
        await waitFor(() => expect(screen.queryByRole("button", { name: "Desfazer" })).not.toBeInTheDocument());
        expect(screen.getByText("Está nas tarefas")).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Tentar de novo" })).not.toBeInTheDocument();
    });

    it("com a tarefa que não pode mais sair, só informa", async () => {
        tarefaId = "t9";
        podeRemover = false;
        renderizar();

        expect(await screen.findByText("Está nas tarefas")).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Desfazer" })).not.toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Adicionar às tarefas" })).not.toBeInTheDocument();
    });

    it("em bloqueio resolvido só informa, sem ações", async () => {
        tarefaId = "t9";
        status = "resolved";
        renderizar();

        expect(await screen.findByText("Está nas tarefas")).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Desfazer" })).not.toBeInTheDocument();
    });
});
