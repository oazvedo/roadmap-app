import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import type { Fase } from "../tipos";
import { FaseDaTrilha } from "./FaseDaTrilha";

const FASE: Fase = {
    id: "f1",
    order: 1,
    title: "Base",
    objective: "Aprender",
    topics: [],
    estimatedWeeks: 4,
    status: "in_progress",
    skills: [],
    tasks: [],
    updatedAt: "2026-12-22T00:00:00Z",
};

it("anima só a fase concluída com a tela aberta", () => {
    const tela = render(<FaseDaTrilha fase={FASE} />);
    tela.rerender(<FaseDaTrilha fase={{ ...FASE, status: "completed" }} />);

    expect(screen.getByRole("article")).toHaveAttribute("data-entrada", "concluida");
});

it("não anima a fase que já chegou concluída", () => {
    render(<FaseDaTrilha fase={{ ...FASE, status: "completed" }} />);

    expect(screen.getByRole("article")).not.toHaveAttribute("data-entrada");
});

it.each([
    [1, "Ver a tarefa"],
    [2, "Ver as 2 tarefas"],
])("com %i tarefas, oferece %s", (quantidade, rotulo) => {
    const tasks: Fase["tasks"] = [];
    for (let indice = 0; indice < quantidade; indice++) {
        tasks.push({ id: `t${indice}`, title: "Estudar", type: "study", isRequired: true, status: "todo" });
    }
    render(<FaseDaTrilha fase={{ ...FASE, tasks }} />);

    expect(screen.getByText(rotulo)).toBeInTheDocument();
});
