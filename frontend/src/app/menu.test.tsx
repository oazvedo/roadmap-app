import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { beforeEach, describe, expect, it } from "vitest";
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

    it("pula o menu e leva o foco ao conteúdo", async () => {
        abrir("/endereco-inexistente");
        await userEvent.click(await screen.findByRole("link", { name: "Pular para o conteúdo" }));

        expect(screen.getByRole("main")).toHaveFocus();
    });
});
