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
    tasks: Tarefa[];
    skills: Skill[];
};

export type Tarefa = {
    id: string;
    title: string;
    isRequired: boolean;
    status: StatusTarefa;
};

export type Skill = {
    id: string;
    name: string;
    kind: "hard" | "soft";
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
