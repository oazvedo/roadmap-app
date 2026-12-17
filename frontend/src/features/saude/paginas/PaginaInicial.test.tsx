import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, delay, http } from "msw";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaInicial } from "./PaginaInicial";

const URL_SAUDE = "http://api.teste/health";

function renderizarPagina() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    render(
        <QueryClientProvider client={queryClient}>
            <PaginaInicial />
        </QueryClientProvider>,
    );
}

function responderSaudeOk() {
    return HttpResponse.json({ status: "ok", database: "ok" });
}

describe("PaginaInicial (CA-M1.5)", () => {
    it("mostra o carregando enquanto a API não responde", () => {
        servidorMsw.use(http.get(URL_SAUDE, () => delay("infinite")));

        renderizarPagina();

        expect(screen.getByRole("status")).toHaveTextContent("Verificando o sistema...");
    });

    it("mostra API e banco disponíveis", async () => {
        servidorMsw.use(http.get(URL_SAUDE, responderSaudeOk));

        renderizarPagina();

        expect(await screen.findAllByText("Disponível")).toHaveLength(2);
    });

    it("mostra o banco indisponível quando a API responde 503", async () => {
        const corpo = { status: "degraded", database: "unavailable" };
        servidorMsw.use(http.get(URL_SAUDE, () => HttpResponse.json(corpo, { status: 503 })));

        renderizarPagina();

        expect(await screen.findByText("Indisponível")).toBeInTheDocument();
        expect(screen.getByText("Disponível")).toBeInTheDocument();
    });

    it("mostra o erro e carrega de novo ao clicar em Tentar novamente", async () => {
        servidorMsw.use(http.get(URL_SAUDE, () => HttpResponse.error()));
        renderizarPagina();
        expect(await screen.findByRole("alert")).toHaveTextContent("API indisponível");

        servidorMsw.use(http.get(URL_SAUDE, responderSaudeOk));
        await userEvent.click(screen.getByRole("button", { name: "Tentar novamente" }));

        expect(await screen.findAllByText("Disponível")).toHaveLength(2);
    });
});
