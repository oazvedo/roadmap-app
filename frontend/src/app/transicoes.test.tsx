import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { beforeEach, describe, expect, it } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";
import { rotas } from "./rotas";

const API = "http://api.teste";

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter(rotas, { initialEntries: ["/endereco-inexistente"] })} />
        </QueryClientProvider>,
    );
}

function movimentoNaTela() {
    return document.querySelector("[data-movimento]")?.getAttribute("data-movimento");
}

beforeEach(() => {
    servidorMsw.use(
        http.get(`${API}/auth/me`, () => HttpResponse.json({ id: "1", email: "ana@example.com" })),
        http.get(`${API}/ai-config`, () => HttpResponse.json({ maskedKey: "sk-ant-••••7f3a" })),
        http.get(`${API}/roadmaps`, () => HttpResponse.json({ items: [], page: 1, pageSize: 1, totalItems: 0, totalPages: 0 })),
        http.get(`${API}/health`, () => HttpResponse.json({ status: "ok", database: "ok" })),
    );
});

describe("transições entre telas", () => {
    it("não anima a primeira tela e anima a troca pelo menu", async () => {
        renderizar();

        expect(movimentoNaTela()).toBeUndefined();
        await userEvent.click(screen.getByRole("link", { name: "Roadmap" }));

        expect(movimentoNaTela()).toBe("troca");
    });

    it("pelo teclado, troca na hora", async () => {
        renderizar();
        screen.getByRole("link", { name: "Roadmap" }).focus();
        await userEvent.keyboard("{Enter}");

        expect(movimentoNaTela()).toBeUndefined();
    });
});
