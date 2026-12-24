import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ContextoDetalheDaTarefa } from "../detalhe-da-tarefa";
import type { StatusTarefa } from "../tipos";
import { TarefasDaFase } from "./TarefasDaFase";

function tarefa(titulo: string, status: StatusTarefa) {
    return { id: titulo, title: titulo, type: "study", isRequired: true, status };
}

describe("TarefasDaFase (RF-04)", () => {
    it("marca, desmarca, dispensa e retoma", async () => {
        const aoMudar = vi.fn();
        render(<TarefasDaFase tarefas={[tarefa("Ler", "todo"), tarefa("Praticar", "done"), tarefa("Escrever", "skipped")]} aoMudar={aoMudar} />);
        expect(screen.getByText("1 de 3 tarefas, 1 dispensada")).toBeInTheDocument();

        await userEvent.click(screen.getByRole("checkbox", { name: "Ler" }));
        await userEvent.click(screen.getByRole("checkbox", { name: "Praticar" }));
        await userEvent.click(screen.getByRole("button", { name: "Dispensar: Ler" }));
        await userEvent.click(screen.getByRole("button", { name: "Retomar: Escrever" }));

        expect(aoMudar.mock.calls).toEqual([
            ["Ler", "done"],
            ["Praticar", "todo"],
            ["Ler", "skipped"],
            ["Escrever", "todo"],
        ]);
    });

    it("o título abre e fecha o detalhe da tarefa pelo teclado, sem marcar (CA-05.2)", async () => {
        const aoMudar = vi.fn();
        render(
            <ContextoDetalheDaTarefa value={(tarefaId) => <p>Notas de {tarefaId}</p>}>
                <TarefasDaFase tarefas={[tarefa("Ler", "todo")]} aoMudar={aoMudar} />
            </ContextoDetalheDaTarefa>,
        );
        const titulo = screen.getByRole("button", { name: "Ler" });

        titulo.focus();
        await userEvent.keyboard("{Enter}");
        expect(screen.getByText("Notas de Ler")).toBeInTheDocument();
        expect(titulo).toHaveAttribute("aria-expanded", "true");

        await userEvent.keyboard("{Enter}");
        expect(screen.queryByText("Notas de Ler")).not.toBeInTheDocument();
        expect(aoMudar).not.toHaveBeenCalled();
    });

    it("marca a tarefa vinda de um conselho como sugestão da IA (CA-04.11)", () => {
        const conselho = { ...tarefa("Ensaiar", "todo"), isRequired: false, origin: "blocker" as const };
        render(<TarefasDaFase tarefas={[conselho]} aoMudar={vi.fn()} />);

        expect(screen.getByText("(Sugestão da IA, opcional)", { exact: false })).toBeInTheDocument();
    });
});
