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
    suggestions: { text: string; taskId: string | null }[];
    detectedAt: string;
    resolvedAt: string | null;
};
