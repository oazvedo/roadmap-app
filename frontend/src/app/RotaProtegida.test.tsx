import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";
import { RotaProtegida } from "./RotaProtegida";

const URL_USUARIO = "http://api.teste/auth/me";

function renderizarRotas(caminho: string) {
    const roteador = createMemoryRouter(
        [
            { element: <RotaProtegida />, children: [{ path: "/area", element: <p>Área logada</p> }] },
            { path: "/entrar", element: <p>Tela de login</p> },
        ],
        { initialEntries: [caminho] },
    );
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={roteador} />
        </QueryClientProvider>,
    );
    return roteador;
}

describe("RotaProtegida (CA-RF01.6)", () => {
    it("mostra a área logada quando há sessão", async () => {
        servidorMsw.use(http.get(URL_USUARIO, () => HttpResponse.json({ id: "1", email: "ana@example.com" })));

        renderizarRotas("/area");

        expect(await screen.findByText("Área logada")).toBeInTheDocument();
    });

    it("leva ao login guardando a rota de origem quando não há sessão", async () => {
        const corpo = { error: { code: "unauthenticated", message: "Não autenticado." } };
        servidorMsw.use(http.get(URL_USUARIO, () => HttpResponse.json(corpo, { status: 401 })));

        const roteador = renderizarRotas("/area");

        expect(await screen.findByText("Tela de login")).toBeInTheDocument();
        expect(roteador.state.location.state).toMatchObject({ origem: { pathname: "/area" } });
    });

    it("mostra o erro, sem redirecionar, quando a API não responde", async () => {
        servidorMsw.use(http.get(URL_USUARIO, () => HttpResponse.error()));

        renderizarRotas("/area");

        expect(await screen.findByRole("alert")).toHaveTextContent("API indisponível");
    });
});
