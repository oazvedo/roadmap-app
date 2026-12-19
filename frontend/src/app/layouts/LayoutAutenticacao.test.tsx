import { render, screen } from "@testing-library/react";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { expect, it } from "vitest";
import { type DadosTelaPublica, LayoutAutenticacao } from "./LayoutAutenticacao";

const DADOS: DadosTelaPublica = {
    comentario: "// progressão de carreira para devs",
    tituloInicio: "Do cargo atual ao cargo que você",
    tituloDestaque: "quer.",
    apoio: "Texto de apoio.",
    linkCabecalho: { texto: "Criar conta", para: "/criar-conta" },
};

it("mostra o hero, o link do cabeçalho e o cartão da rota (CA-RF01.8)", () => {
    const roteador = createMemoryRouter(
        [{ element: <LayoutAutenticacao />, children: [{ path: "/entrar", handle: DADOS, element: <p>Conteúdo do cartão</p> }] }],
        { initialEntries: ["/entrar"] },
    );

    render(<RouterProvider router={roteador} />);

    expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent("Do cargo atual ao cargo que você quer.");
    expect(screen.getByRole("link", { name: "Criar conta" })).toHaveAttribute("href", "/criar-conta");
    expect(screen.getByText("Conteúdo do cartão")).toBeInTheDocument();
});
