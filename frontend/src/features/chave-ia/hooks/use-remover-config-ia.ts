import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { removerConfigIa } from "../api/chave-ia-api";
import { CHAVE_CONFIG_IA } from "./use-config-ia";

export function useRemoverConfigIa() {
    const queryClient = useQueryClient();

    return useMutation<void, ErroApi>({
        mutationFn: removerConfigIa,
        onSuccess: () => queryClient.setQueryData(CHAVE_CONFIG_IA, null),
    });
}
