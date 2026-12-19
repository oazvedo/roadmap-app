import { useMutation } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { type DadosSalvarConfigIa, salvarConfigIa } from "../api/chave-ia-api";
import type { ConfigIa } from "../tipos";

export function useSalvarConfigIa() {
    // gcTime 0: os dados enviados carregam a chave e não ficam no cache.
    return useMutation<ConfigIa, ErroApi, DadosSalvarConfigIa>({ mutationFn: salvarConfigIa, gcTime: 0 });
}
