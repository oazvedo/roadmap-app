import { render, screen } from "@testing-library/react";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { expect, it } from "vitest";
import { type DadosTelaPublica, LayoutAutenticacao } from "./LayoutAutenticacao";

const DADOS: DadosTelaPublica = { tituloDaFaixa: "Do cargo de hoje ao cargo que você quer", jaComecou: true };

it("mostra a faixa com a linha e o conteúdo da rota (CA-RF01.8)", () => {
    const roteador = createMemoryRouter(
        [{ element: <LayoutAutenticacao />, children: [{ path: "/entrar", handle: DADOS, element: <p>Conteúdo da rota</p> }] }],
        { initialEntries: ["/entrar"] },
    );

    render(<RouterProvider router={roteador} />);

    expect(screen.getByText("Do cargo de hoje ao cargo que você quer")).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "Linha que sobe em cinco degraus" })).toBeInTheDocument();
    expect(screen.getByText("Conteúdo da rota")).toBeInTheDocument();
});
