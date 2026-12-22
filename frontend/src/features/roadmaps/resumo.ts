import type { Roadmap } from "./tipos";

export function resumirDuracao(roadmap: Roadmap): string {
    let semanas = 0;
    for (const fase of roadmap.phases) {
        semanas += fase.estimatedWeeks ?? 0;
    }
    return `${roadmap.phases.length} fases em ${semanas} semanas`;
}
