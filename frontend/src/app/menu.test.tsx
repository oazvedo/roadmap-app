import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";
import { rotas } from "./rotas";

const API = "http://api.teste";

function abrir(caminho: string) {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter(rotas, { initialEntries: [caminho] })} />
        </QueryClientProvider>,
    );
}

beforeEach(() => {
    servidorMsw.use(
        http.get(`${API}/auth/me`, () => HttpResponse.json({ id: "1", email: "ana@example.com" })),
        http.get(`${API}/ai-config`, () =>
            HttpResponse.json({ provider: "anthropic", model: null, baseUrl: null, maskedKey: "sk-ant-••••7f3a", status: "valid", lastTestedAt: null }),
        ),
    );
});

describe("menu", () => {
    it("abre a tela escolhida no topo", async () => {
        const rolar = vi.spyOn(window, "scrollTo").mockImplementation(() => {});
        abrir("/");
        const menu = await screen.findByRole("navigation", { name: "Principal" });
        rolar.mockClear();

        await userEvent.click(within(menu).getByRole("link", { name: "Diário" }));

        await waitFor(() => expect(rolar).toHaveBeenCalledWith(0, 0));
        rolar.mockRestore();
    });

    it("destaca só o item da tela atual e mostra o e-mail da conta", async () => {
        abrir("/endereco-inexistente/abaixo");
        const menu = await screen.findByRole("navigation", { name: "Principal" });
        await userEvent.click(within(menu).getByRole("link", { name: "Chave de IA" }));
        await screen.findByRole("heading", { name: "Chave de IA" });

        // Sair da página não encontrada troca de layout, e o menu é outro.
        const menuAtual = screen.getByRole("navigation", { name: "Principal" });
        const atuais = menuAtual.querySelectorAll('[aria-current="page"]');
        expect(atuais).toHaveLength(1);
        expect(atuais[0]).toHaveTextContent("Chave de IA");
        expect(within(menuAtual).getByText("ana@example.com")).toBeInTheDocument();
    });

    it("mostra o número de bloqueios abertos e some quando eles acabam", async () => {
        const bloqueio = { id: "b1", severity: "low", status: "open", summary: "Travado.", origin: { type: "task", id: "t1", name: "Feedback" } };
        const abertos = [{ ...bloqueio, evidences: [], suggestions: [], detectedAt: "2026-03-06T12:00:00Z", resolvedAt: null }];
        servidorMsw.use(
            http.get(`${API}/blockers`, () => HttpResponse.json({ items: abertos, page: 1, pageSize: 20, totalItems: abertos.length, totalPages: 1 })),
            http.post(`${API}/blockers/b1/resolve`, () => HttpResponse.json(abertos.pop())),
        );
        abrir("/bloqueios");

        const link = await screen.findByRole("link", { name: /^Bloqueios\s*1 bloqueio aberto$/ });
        await userEvent.click(await screen.findByRole("button", { name: "Marcar como resolvido" }));

        await waitFor(() => expect(link).toHaveAccessibleName("Bloqueios"));
    });

    it("abre sem número quando a contagem falha", async () => {
        servidorMsw.use(http.get(`${API}/blockers`, () => HttpResponse.json(null, { status: 500 })));
        abrir("/bloqueios");
        await screen.findByText("Não foi possível carregar os bloqueios");

        expect(screen.getByRole("link", { name: "Bloqueios" })).toHaveAttribute("aria-current", "page");
    });

    it("pula o menu e leva o foco ao conteúdo", async () => {
        abrir("/endereco-inexistente");
        await userEvent.click(await screen.findByRole("link", { name: "Pular para o conteúdo" }));

        expect(screen.getByRole("main")).toHaveFocus();
    });
});
