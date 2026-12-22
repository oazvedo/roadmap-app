import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { buscarRoadmapMaisRecente } from "../api/roadmaps-api";
import type { Roadmap } from "../tipos";

export const CHAVE_ROADMAPS = ["roadmaps"];

export function useRoadmapMaisRecente() {
    return useQuery<Roadmap | null, ErroApi>({ queryKey: [...CHAVE_ROADMAPS, "mais-recente"], queryFn: buscarRoadmapMaisRecente });
}
