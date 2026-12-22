import { act, fireEvent, render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { RegiaoToasts } from "./RegiaoToasts";
import { DURACAO_DA_SAIDA_MS, type NovoToast, mostrarToast } from "./fila-toasts";

const SALVA: NovoToast = { tipo: "sucesso", titulo: "Nota salva" };
const COM_ACAO: NovoToast = { tipo: "sucesso", titulo: "Roadmap criado", acao: { texto: "Ver roadmap", para: "/roadmap" } };
const FALHA: NovoToast = { tipo: "erro", titulo: "A nota não foi salva" };

function renderizar() {
    render(
        <MemoryRouter>
            <button type="button">Fora</button>
            <RegiaoToasts />
        </MemoryRouter>,
    );
}

function mostrar(...novos: NovoToast[]) {
    act(() => novos.forEach(mostrarToast));
}

function passar(ms: number) {
    act(() => vi.advanceTimersByTime(ms));
}

function toastDe(titulo: string) {
    return screen.getByText(titulo).closest("p")!.parentElement!;
}

describe("RegiaoToasts (RF-17)", () => {
    beforeEach(() => {
        vi.useFakeTimers();
        renderizar();
    });

    afterEach(() => vi.useRealTimers());

    it("fecha a confirmação em 5 segundos e a que tem ação em 8", () => {
        mostrar(SALVA, COM_ACAO);

        passar(4_999);
        expect(toastDe("Nota salva")).not.toHaveAttribute("inert");
        passar(1 + DURACAO_DA_SAIDA_MS);
        expect(screen.queryByText("Nota salva")).not.toBeInTheDocument();
        expect(screen.getByText("Roadmap criado")).toBeInTheDocument();
        passar(3_000);
        expect(screen.queryByText("Roadmap criado")).not.toBeInTheDocument();
    });

    it("mantém o erro até a pessoa fechar e o anuncia como alerta (CA-17.3, CA-17.8)", () => {
        mostrar(FALHA);
        passar(60_000);

        expect(screen.getByRole("alert")).toHaveTextContent("A nota não foi salva");
        fireEvent.click(screen.getByRole("button", { name: "Fechar aviso" }));
        passar(DURACAO_DA_SAIDA_MS);
        expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    });

    it("para de contar com o mouse em cima e continua de onde parou", () => {
        mostrar(SALVA);
        passar(4_000);
        fireEvent.pointerEnter(toastDe("Nota salva"), { pointerType: "mouse" });
        passar(60_000);
        fireEvent.pointerLeave(toastDe("Nota salva"));

        passar(999);
        expect(toastDe("Nota salva")).not.toHaveAttribute("inert");
        passar(1);
        expect(toastDe("Nota salva")).toHaveAttribute("inert");
    });

    it("não rouba o foco, para de contar com o foco dentro e o devolve ao fechar com Esc (CA-17.8)", () => {
        const fora = screen.getByRole("button", { name: "Fora" });
        fora.focus();
        mostrar(SALVA);
        expect(fora).toHaveFocus();

        act(() => screen.getByRole("button", { name: "Fechar aviso" }).focus());
        passar(60_000);
        expect(toastDe("Nota salva")).not.toHaveAttribute("inert");
        fireEvent.keyDown(document.activeElement!, { key: "Escape" });

        expect(toastDe("Nota salva")).toHaveAttribute("inert");
        expect(fora).toHaveFocus();
    });

    it("mostra no máximo 3: sai o mais antigo, e os erros ficam", () => {
        mostrar(FALHA, SALVA, COM_ACAO, { tipo: "info", titulo: "Chave salva sem verificação" });
        passar(DURACAO_DA_SAIDA_MS);

        expect(screen.getByText("A nota não foi salva")).toBeInTheDocument();
        expect(screen.queryByText("Nota salva")).not.toBeInTheDocument();
        expect(screen.getAllByRole("button", { name: "Fechar aviso" })).toHaveLength(3);
    });
});
