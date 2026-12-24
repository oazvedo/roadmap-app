export type Severidade = "low" | "medium" | "high";

export type StatusBloqueio = "open" | "resolved";

export type Bloqueio = {
    id: string;
    severity: Severidade;
    status: StatusBloqueio;
    summary: string;
    origin: { type: "task" | "skill"; id: string; name: string };
    /** `noteDate` é AAAA-MM-DD, sem fuso. */
    evidences: { noteId: string; noteDate: string; excerpt: string }[];
    /** `removable`: a tarefa ainda está a fazer e sem notas. */
    suggestions: { text: string; taskId: string | null; removable: boolean }[];
    detectedAt: string;
    resolvedAt: string | null;
};

/** Por que não dá para analisar: os mesmos códigos do 422 da análise. */
export type MotivoSemAnalise = "not_enough_notes" | "no_active_roadmap" | "ai_key_required";

export type ResumoBloqueios = {
    openTotal: number;
    resolvedTotal: number;
    periodDays: number;
    notesInPeriod: number;
    currentPhaseTasks: number;
    unavailableReason: MotivoSemAnalise | null;
};

export type ResultadoAnalise = {
    opened: number;
    updated: number;
};
