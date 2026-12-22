import { resumirDuracao } from "./resumo";
import type { Fase, Roadmap, StatusTarefa, Tarefa } from "./tipos";

export function foiAceita(fase: Fase): boolean {
    return estaEmCurso(fase) || fase.status === "completed";
}

export function estaEmCurso(fase: Fase): boolean {
    return fase.status === "accepted" || fase.status === "in_progress";
}

export function podeSerEditada(fase: Fase): boolean {
    return fase.status === "proposed" || estaEmCurso(fase);
}

export function contarAceitas(fases: Fase[]): number {
    return fases.filter(foiAceita).length;
}

/** A primeira fase que ainda não terminou; `undefined` quando todas terminaram. */
export function faseAtual(fases: Fase[]): Fase | undefined {
    return fases.find((fase) => fase.status !== "completed");
}

export function resumirAndamento(roadmap: Roadmap): string {
    const total = roadmap.phases.length;
    const aceitas = contarAceitas(roadmap.phases);
    const atual = faseAtual(roadmap.phases);

    if (roadmap.status === "draft") {
        return `Rascunho com ${resumirDuracao(roadmap)}. Aceite a fase 1 para começar; as outras podem esperar.`;
    }
    if (roadmap.status === "completed" || !atual) {
        return `Você concluiu as ${total} fases.`;
    }
    if (roadmap.status === "archived") {
        return `Roadmap arquivado, com ${aceitas} de ${total} fases aceitas.`;
    }
    const resumo = aceitas === 1 ? `${total} fases, 1 aceita.` : `${total} fases, ${aceitas} aceitas.`;
    if (estaEmCurso(atual)) {
        return `${resumo} Você está na fase ${atual.order}.`;
    }
    return `${resumo} Aceite a fase ${atual.order} para continuar.`;
}

export function contarObrigatoriasAbertas(tarefas: Tarefa[]): number {
    return tarefas.filter((tarefa) => tarefa.isRequired && estaAberta(tarefa)).length;
}

export function estaAberta(tarefa: Tarefa): boolean {
    return tarefa.status === "todo" || tarefa.status === "in_progress";
}

export function resumirTarefas(tarefas: Tarefa[]): string {
    const concluidas = tarefas.filter((tarefa) => tarefa.status === "done").length;
    const dispensadas = tarefas.filter((tarefa) => tarefa.status === "skipped").length;
    const resumo = `${concluidas} de ${tarefas.length} tarefas`;

    if (dispensadas === 0) {
        return resumo;
    }
    return `${resumo}, ${dispensadas} ${dispensadas === 1 ? "dispensada" : "dispensadas"}`;
}

export function comTarefaMudada(roadmap: Roadmap, tarefaId: string, status: StatusTarefa): Roadmap {
    const phases: Fase[] = [];
    for (const fase of roadmap.phases) {
        const tasks = fase.tasks.map((tarefa) => (tarefa.id === tarefaId ? { ...tarefa, status } : tarefa));
        phases.push({ ...fase, tasks });
    }
    return { ...roadmap, phases };
}
