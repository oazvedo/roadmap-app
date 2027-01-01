export type StatusSkill = "missing" | "in_progress" | "mastered";

export type Skill = {
    id: string;
    name: string;
    kind: "hard" | "soft";
    category: string | null;
    status: StatusSkill;
    progress: number;
};

export type ResumoSkills = {
    total: number;
    mastered: number;
    percentage: number;
};
