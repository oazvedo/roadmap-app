import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { buscarResumo } from "../api/bloqueios-api";
import type { ResumoBloqueios } from "../tipos";
import { CHAVE_BLOQUEIOS } from "./use-bloqueios";

export function useResumoBloqueios() {
    return useQuery<ResumoBloqueios, ErroApi>({ queryKey: [...CHAVE_BLOQUEIOS, "resumo"], queryFn: buscarResumo });
}
