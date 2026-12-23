import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";
import { rotas } from "./rotas";

const API = "http://api.teste";
const CHAVE = { provider: "anthropic", model: null, baseUrl: null, maskedKey: "sk-ant-••••7f3a", status: "valid", lastTestedAt: null };

function abrir(caminho: string) {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter(rotas, { initialEntries: [caminho] })} />
        </QueryClientProvider>,
    );
}

beforeEach(() => {
    vi.stubGlobal("matchMedia", (consulta: string) => ({
        matches: consulta.includes("max-width"),
        addEventListener: () => undefined,
        removeEventListener: () => undefined,
    }));
    servidorMsw.use(
        http.get(`${API}/auth/me`, () => HttpResponse.json({ id: "1", email: "ana@example.com" })),
        http.get(`${API}/ai-config`, () => HttpResponse.json(CHAVE)),
    );
});

afterEach(() => {
    vi.unstubAllGlobals();
});

describe("barra inferior no celular", () => {
    it("abre o Mais, fecha com Esc e devolve o foco", async () => {
        abrir("/endereco-inexistente");
        const mais = await screen.findByRole("button", { name: "Mais" });
        await userEvent.click(mais);

        const folha = screen.getByRole("dialog", { name: "Mais" });
        expect(within(folha).getByRole("link", { name: "Chave de IA" })).toBeInTheDocument();
        expect(within(folha).getByRole("button", { name: "Sair" })).toBeInTheDocument();
        await userEvent.keyboard("{Escape}");

        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
        // O foco volta um quadro depois de a folha fechar.
        await waitFor(() => expect(mais).toHaveFocus());
    });

    it("destaca o Mais nas telas que ficam dentro dele", async () => {
        abrir("/configuracoes/ia");

        expect(await screen.findByRole("button", { name: "Mais" })).toHaveAttribute("aria-current", "page");
        expect(screen.getByRole("link", { name: "Roadmap" })).not.toHaveAttribute("aria-current");
    });

    it("leva os bloqueios para o Mais, com o número", async () => {
        const pagina = { items: [], page: 1, pageSize: 20, totalItems: 2, totalPages: 1 };
        servidorMsw.use(http.get(`${API}/blockers`, () => HttpResponse.json(pagina)));
        abrir("/bloqueios");
        const mais = await screen.findByRole("button", { name: /^Mais\s*2 bloqueios abertos$/ });

        expect(mais).toHaveAttribute("aria-current", "page");
        expect(screen.queryByRole("link", { name: /^Bloqueios/ })).not.toBeInTheDocument();
        await userEvent.click(mais);

        const folha = screen.getByRole("dialog", { name: "Mais" });
        expect(within(folha).getByRole("link", { name: /^Bloqueios\s*2 bloqueios abertos$/ })).toBeInTheDocument();
    });

    it("some na conversa, que ganha o Voltar", async () => {
        abrir("/roadmap/novo");

        expect(await screen.findByRole("link", { name: "Voltar" })).toHaveAttribute("href", "/roadmap");
        expect(screen.queryByRole("navigation", { name: "Principal" })).not.toBeInTheDocument();
    });
});
