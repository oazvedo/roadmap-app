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

export type Fase = {
    id: string;
    order: number;
    title: string;
    objective: string;
    topics: string[];
    estimatedWeeks: number | null;
    status: string;
    tasks: Tarefa[];
    skills: Skill[];
};

export type Tarefa = {
    id: string;
    title: string;
    isRequired: boolean;
};

export type Skill = {
    id: string;
    name: string;
    kind: "technical" | "soft";
};

export type ResumoRoadmap = {
    id: string;
};

export type Roadmap = {
    id: string;
    currentRole: string;
    targetRole: string;
    status: string;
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
