import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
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
});
