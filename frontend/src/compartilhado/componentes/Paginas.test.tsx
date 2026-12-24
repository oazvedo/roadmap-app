import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { Paginas } from "./Paginas";

const rolar = vi.fn();

function abrirComListaEm(topo: number, aoMudarPagina = vi.fn()) {
    Element.prototype.scrollIntoView = rolar;
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({ top: topo } as DOMRect);
    const pagina = { items: [], page: 1, pageSize: 20, totalItems: 25, totalPages: 2 };
    render(
        <div>
            <Paginas rotulo="Páginas" pagina={pagina} estaTrocando={false} aoMudarPagina={aoMudarPagina} />
        </div>,
    );
    return aoMudarPagina;
}

afterEach(() => {
    rolar.mockReset();
    vi.restoreAllMocks();
});

describe("Paginas", () => {
    it("volta ao começo da lista quando ele ficou acima da tela", async () => {
        const aoMudarPagina = abrirComListaEm(-800);

        await userEvent.click(screen.getByRole("button", { name: "Próxima" }));

        expect(rolar).toHaveBeenCalledWith({ block: "start" });
        expect(aoMudarPagina).toHaveBeenCalledWith(2);
    });

    it("não rola quando o começo da lista está à vista", async () => {
        abrirComListaEm(120);

        await userEvent.click(screen.getByRole("button", { name: "Próxima" }));

        expect(rolar).not.toHaveBeenCalled();
    });
});
