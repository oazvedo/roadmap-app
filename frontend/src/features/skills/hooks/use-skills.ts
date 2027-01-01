import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import type { Pagina } from "@/compartilhado/api/pagina";
import { listarSkills, resumirSkills } from "../api/skills-api";
import type { ResumoSkills, Skill } from "../tipos";

export const CHAVE_SKILLS = ["skills"];

export function useSkills(roadmapId: string, faseId: string, numeroDaPagina: number) {
    return useQuery<Pagina<Skill>, ErroApi>({
        queryKey: [...CHAVE_SKILLS, "lista", roadmapId, faseId, numeroDaPagina],
        queryFn: () => listarSkills(roadmapId, faseId, numeroDaPagina),
    });
}

export function useResumoSkills(roadmapId: string, faseId: string) {
    return useQuery<ResumoSkills, ErroApi>({
        queryKey: [...CHAVE_SKILLS, "resumo", roadmapId, faseId],
        queryFn: () => resumirSkills(roadmapId, faseId),
    });
}
