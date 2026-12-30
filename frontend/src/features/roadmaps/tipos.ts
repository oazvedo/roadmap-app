/** Contrato de POST /roadmaps. */
export type PedidoRoadmap = {
    currentRole: string;
    targetRole: string;
    experienceYears?: number;
    currentStack?: string[];
    weeklyHours?: number;
    targetDate?: string;
    goals?: string;
};

export type StatusRoadmap = "draft" | "active" | "completed" | "archived";
export type StatusFase = "proposed" | "accepted" | "in_progress" | "completed" | "rejected";

export type StatusTarefa = "todo" | "in_progress" | "done" | "skipped";

export type Fase = {
    id: string;
    order: number;
    title: string;
    objective: string;
    topics: string[];
    estimatedWeeks: number | null;
    status: StatusFase;
    updatedAt: string;
    tasks: Tarefa[];
    skills: Skill[];
};

/** Contrato de PUT /roadmaps/{id}/phases/{faseId}. Item sem id é novo; o que falta sai da fase. */
export type ConteudoFase = {
    title: string;
    objective: string;
    estimatedWeeks: number | null;
    topics: string[];
    tasks: { id?: string; title: string; type: string; isRequired: boolean }[];
    /** `tasks` traz posições na lista de tarefas acima, a partir de 0. */
    skills: { id?: string; name: string; kind: Skill["kind"]; category: string | null; tasks: number[] }[];
};

export type Tarefa = {
    id: string;
    title: string;
    type: string;
    isRequired: boolean;
    status: StatusTarefa;
    /** `blocker` e `interview` são conselhos da IA (RF-04). */
    origin?: "roadmap" | "blocker" | "interview";
};

export type Skill = {
    id: string;
    name: string;
    kind: "hard" | "soft";
    category: string | null;
    taskIds: string[];
};

export type ResumoRoadmap = {
    id: string;
    status: StatusRoadmap;
};

export type Roadmap = {
    id: string;
    currentRole: string;
    targetRole: string;
    status: StatusRoadmap;
    phases: Fase[];
};

/** Textos como a pessoa digitou. */
export type Detalhes = {
    anos: string;
    horas: string;
    prazo: string;
    stack: string;
    objetivos: string;
};
