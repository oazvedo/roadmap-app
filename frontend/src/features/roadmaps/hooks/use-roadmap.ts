import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { buscarRoadmap } from "../api/roadmaps-api";
import { type EscolhaRoadmap, escolherRoadmap } from "../escolha";
import type { Roadmap } from "../tipos";

export const CHAVE_ROADMAPS = ["roadmaps"];
export const CHAVE_ESCOLHA = [...CHAVE_ROADMAPS, "escolha"];

export function chaveDoRoadmap(id: string) {
    return [...CHAVE_ROADMAPS, "detalhes", id];
}

export function useRoadmap(id: string) {
    return useQuery<Roadmap, ErroApi>({ queryKey: chaveDoRoadmap(id), queryFn: () => buscarRoadmap(id) });
}

export function useEscolhaRoadmap() {
    return useQuery<EscolhaRoadmap, ErroApi>({ queryKey: CHAVE_ESCOLHA, queryFn: escolherRoadmap });
}
