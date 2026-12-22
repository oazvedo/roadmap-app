import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { buscarConfigIa } from "../api/chave-ia-api";
import type { ConfigIa } from "../tipos";

export const CHAVE_CONFIG_IA = ["config-ia"];

export function useConfigIa() {
    return useQuery<ConfigIa | null, ErroApi>({ queryKey: CHAVE_CONFIG_IA, queryFn: buscarConfigIa });
}
