import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { beforeEach, describe, expect, it } from "vitest";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { Bloqueio, ResumoBloqueios, Severidade } from "../tipos";
import { PaginaBloqueios } from "./PaginaBloqueios";

const API = "http://api.teste";
const RESUMO: ResumoBloqueios = {
    openTotal: 1,
    resolvedTotal: 0,
    periodDays: 14,
    notesInPeriod: 5,
    currentPhaseTasks: 4,
    unavailableReason: null,
};

let abertos: Bloqueio[];

function bloqueio(name: string, severity: Severidade): Bloqueio {
    return {
        id: name,
        severity,
        status: "open",
        summary: "Vem sendo adiado.",
        origin: { type: "task", id: "t1", name },
        evidences: [],
        suggestions: [],
        detectedAt: "2026-03-06T12:00:00Z",
        resolvedAt: null,
    };
}

function comResumo(resumo: Partial<ResumoBloqueios> = {}) {
    servidorMsw.use(http.get(`${API}/blockers/summary`, () => HttpResponse.json({ ...RESUMO, ...resumo })));
}

/** Cada chamada responde com a próxima resposta; devolve as chaves de idempotência recebidas. */
function comAnalises(...respostas: (() => Response | Promise<Response>)[]) {
    const chaves: (string | null)[] = [];
    servidorMsw.use(
        http.post(`${API}/blockers/analyses`, ({ request }) => {
            chaves.push(request.headers.get("Idempotency-Key"));
            return respostas[chaves.length - 1]();
        }),
    );
    return chaves;
}

function analiseCom(opened: number, updated: number) {
    return () => HttpResponse.json({ opened, updated }, { status: 201 });
}

function falhaCom(status: number, code: string, message: string) {
    return () => HttpResponse.json({ error: { code, message } }, { status });
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter([{ path: "/", element: <PaginaBloqueios /> }])} />
        </QueryClientProvider>,
    );
}

async function analisar() {
    await screen.findByRole("article");
    await userEvent.click(await screen.findByRole("button", { name: "Analisar progresso" }));
}

function titulos() {
    return screen.getAllByRole("heading", { level: 2, name: /^Tarefa:/ }).map((titulo) => titulo.textContent);
}

beforeEach(() => {
    abertos = [bloqueio("Dar feedback", "high")];
    comResumo();
    servidorMsw.use(http.get(`${API}/blockers`, () => HttpResponse.json({ items: abertos, page: 1, pageSize: 20, totalItems: abertos.length, totalPages: 1 })));
});

describe("analisar progresso", () => {
    it("mantém a ordem da API, por severidade", async () => {
        abertos = [bloqueio("Mais grave", "high"), bloqueio("Menos grave", "low")];
        renderizar();
        await screen.findAllByRole("article");

        expect(titulos()).toEqual(["Tarefa: Mais grave", "Tarefa: Menos grave"]);
    });

    it("desativa o botão com a lista visível e depois mostra o que mudou", async () => {
        let liberar!: () => void;
        const espera = new Promise<void>((resolve) => (liberar = resolve));
        const chaves = comAnalises(async () => {
            await espera;
            return analiseCom(1, 2)();
        });
        renderizar();
        await analisar();

        expect(await screen.findByText(/^Analisando as suas notas/)).toBeInTheDocument();
        expect(screen.getByRole("button", { name: /Analisar progresso/ })).toHaveAttribute("aria-disabled", "true");
        expect(screen.getByRole("article")).toBeInTheDocument();

        abertos = [...abertos, bloqueio("Novo", "medium")];
        liberar();

        expect(await screen.findByText("Análise concluída: 1 bloqueio novo e 2 atualizados.")).toBeInTheDocument();
        await waitFor(() => expect(titulos()).toHaveLength(2));
        expect(chaves).toEqual([expect.stringMatching(/^[0-9a-f-]{36}$/)]);
    });

    it("na falha mantém a lista e tenta de novo com a mesma chave", async () => {
        const chaves = comAnalises(falhaCom(502, "llm_timeout", "O provedor de IA não respondeu."), analiseCom(0, 0), analiseCom(0, 0));
        renderizar();
        await analisar();

        expect(await screen.findByRole("alert")).toHaveTextContent("O provedor de IA não respondeu.");
        expect(screen.getByRole("article")).toBeInTheDocument();
        await userEvent.click(screen.getByRole("button", { name: "Tentar novamente" }));

        expect(await screen.findByText("Análise concluída: nada de novo travando.")).toBeInTheDocument();
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
        await userEvent.click(screen.getByRole("button", { name: "Analisar progresso" }));
        await waitFor(() => expect(chaves).toHaveLength(3));
        expect(chaves[1]).toBe(chaves[0]);
        expect(chaves[2]).not.toBe(chaves[0]);
    });

    it.each(["not_enough_notes", "no_active_roadmap", "ai_key_required"] as const)("no 422 %s mostra o motivo, sem tentar de novo", async (motivo) => {
        comAnalises(() => {
            comResumo({ unavailableReason: motivo });
            return falhaCom(422, motivo, "Não dá para analisar.")();
        });
        renderizar();
        await analisar();

        await waitFor(() => expect(screen.getByRole("button", { name: "Analisar progresso" })).toBeDisabled());
        expect(screen.queryByRole("button", { name: "Tentar novamente" })).not.toBeInTheDocument();
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    });
});
