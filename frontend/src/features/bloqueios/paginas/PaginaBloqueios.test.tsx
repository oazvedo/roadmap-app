import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { Bloqueio } from "../tipos";
import { PaginaBloqueios } from "./PaginaBloqueios";

const API = "http://api.teste";
const BLOQUEIO: Bloqueio = {
    id: "b1",
    severity: "high",
    status: "open",
    summary: "O feedback difícil vem sendo adiado.",
    origin: { type: "task", id: "t1", name: "Dar feedback difícil" },
    evidences: [{ noteId: "n1", noteDate: "2026-03-05", excerpt: "Adiei a conversa de novo" }],
    suggestions: [{ text: "Ensaiar a conversa com alguém", taskId: null }],
    detectedAt: "2026-03-06T12:00:00Z",
    resolvedAt: null,
};

/** Cada filtro devolve a sua lista; resolver passa o bloqueio de uma para a outra. */
function comBloqueios(abertos: Bloqueio[], totalPages = 1) {
    const pedidos: string[] = [];
    const resolvidos: Bloqueio[] = [];
    servidorMsw.use(
        http.get(`${API}/blockers`, ({ request }) => {
            const busca = new URL(request.url).searchParams;
            pedidos.push(`${busca.get("status")}:${busca.get("page")}`);
            const items = busca.get("status") === "open" ? abertos : resolvidos;
            const pages = items.length === 0 ? 0 : totalPages;
            return HttpResponse.json({ items, page: Number(busca.get("page")), pageSize: 20, totalItems: items.length, totalPages: pages });
        }),
        http.post(`${API}/blockers/:id/resolve`, () => {
            const [bloqueio] = abertos.splice(0, 1);
            resolvidos.push({ ...bloqueio, status: "resolved", resolvedAt: "2026-03-07T12:00:00Z" });
            return HttpResponse.json(resolvidos[0]);
        }),
    );
    return pedidos;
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
    return screen.getByRole("button", { name: nome });
}

describe("página de bloqueios", () => {
    it("abre em Abertos com severidade escrita, evidências e próximos passos", async () => {
        const pedidos = comBloqueios([BLOQUEIO]);
        renderizar();
        const cartao = await screen.findByRole("article", { name: "Tarefa: Dar feedback difícil" });

        expect(botao("Abertos")).toHaveAttribute("aria-pressed", "true");
        expect(within(cartao).getByText("Severidade alta")).toBeInTheDocument();
        expect(within(cartao).getByText("5 de março de 2026")).toBeInTheDocument();
        expect(within(cartao).getByText("Adiei a conversa de novo")).toBeInTheDocument();
        expect(within(cartao).getByText("Ensaiar a conversa com alguém")).toBeInTheDocument();
        expect(within(cartao).getByRole("link", { name: "Escrever nota" })).toHaveAttribute("href", "/diario");
        expect(pedidos).toEqual(["open:1"]);
    });

    it("marcar como resolvido move o bloqueio para Resolvidos", async () => {
        comBloqueios([{ ...BLOQUEIO }]);
        renderizar();
        await screen.findByRole("article");
        await userEvent.click(botao("Marcar como resolvido"));

        expect(await screen.findByText("Nenhum bloqueio aberto")).toBeInTheDocument();
        await userEvent.click(botao("Resolvidos"));

        expect(await screen.findByText(/^Resolvido em/)).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Marcar como resolvido" })).not.toBeInTheDocument();
    });

    it("pagina a lista e volta à primeira página ao trocar o filtro", async () => {
        const pedidos = comBloqueios([BLOQUEIO], 2);
        renderizar();
        await userEvent.click(await screen.findByRole("button", { name: "Próxima" }));
        await waitFor(() => expect(pedidos).toContain("open:2"));
        await userEvent.click(botao("Resolvidos"));

        expect(await screen.findByText("Nenhum bloqueio resolvido")).toBeInTheDocument();
        expect(pedidos.at(-1)).toBe("resolved:1");
    });

    it("mostra o erro e tenta carregar de novo", async () => {
        servidorMsw.use(http.get(`${API}/blockers`, () => HttpResponse.json(null, { status: 500 }), { once: true }));
        renderizar();
        await screen.findByText("Não foi possível carregar os bloqueios");
        comBloqueios([BLOQUEIO]);
        await userEvent.click(botao("Tentar novamente"));

        expect(await screen.findByRole("article")).toBeInTheDocument();
    });

    it("mantém o bloqueio quando não consegue resolver", async () => {
        comBloqueios([BLOQUEIO]);
        servidorMsw.use(http.post(`${API}/blockers/b1/resolve`, () => HttpResponse.json(null, { status: 500 })));
        renderizar();
        await screen.findByRole("article");
        await userEvent.click(botao("Marcar como resolvido"));

        expect(await screen.findByText("O bloqueio não foi marcado como resolvido")).toBeInTheDocument();
        expect(screen.getByRole("article")).toBeInTheDocument();
    });
});
