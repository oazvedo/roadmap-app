import { act, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ProgressoGeracao } from "./ProgressoGeracao";

function passar(milissegundos: number) {
    act(() => {
        vi.advanceTimersByTime(milissegundos);
    });
}

beforeEach(() => {
    vi.useFakeTimers();
});

afterEach(() => {
    delete document.documentElement.dataset.interacao;
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe("ProgressoGeracao", () => {
    it("anuncia só a troca de etapa enquanto a porcentagem sobe", () => {
        render(<ProgressoGeracao pronto={false} aoTerminar={vi.fn()} aoCancelar={vi.fn()} />);
        passar(3_500);

        expect(screen.getByText("10%")).toBeInTheDocument();
        expect(screen.getByRole("status")).toHaveTextContent("Pesquisando o que o cargo exige");
        passar(3_500);

        expect(screen.getByRole("status")).toHaveTextContent("Mapeando tópicos de estudo");
    });

    it.each([
        ["ponteiro", "smooth"],
        ["teclado", "instant"],
    ])("ao começar, rola até o progresso sem tirar o foco (%s)", (interacao, comportamento) => {
        document.documentElement.dataset.interacao = interacao;
        const rolar = vi.spyOn(Element.prototype, "scrollIntoView");
        render(<ProgressoGeracao pronto={false} aoTerminar={vi.fn()} aoCancelar={vi.fn()} />);
        passar(3_500);

        expect(rolar).toHaveBeenCalledExactlyOnceWith({ block: "nearest", behavior: comportamento });
        expect(document.body).toHaveFocus();
    });

    it("pronto, mostra 100% e só então termina", () => {
        const aoTerminar = vi.fn();
        render(<ProgressoGeracao pronto aoTerminar={aoTerminar} aoCancelar={vi.fn()} />);

        expect(screen.getByText("100%")).toBeInTheDocument();
        expect(aoTerminar).not.toHaveBeenCalled();
        passar(400);

        expect(aoTerminar).toHaveBeenCalledOnce();
    });

    it("descartado no meio, não deixa temporizador rodando", () => {
        const tela = render(<ProgressoGeracao pronto={false} aoTerminar={vi.fn()} aoCancelar={vi.fn()} />);
        tela.unmount();

        expect(vi.getTimerCount()).toBe(0);
    });
});
