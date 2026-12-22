import { resumirDuracao } from "./resumo";
import type { Fase, Roadmap } from "./tipos";

export function foiAceita(fase: Fase): boolean {
    return estaEmCurso(fase) || fase.status === "completed";
}

export function estaEmCurso(fase: Fase): boolean {
    return fase.status === "accepted" || fase.status === "in_progress";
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
