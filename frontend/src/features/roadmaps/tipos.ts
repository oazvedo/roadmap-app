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
