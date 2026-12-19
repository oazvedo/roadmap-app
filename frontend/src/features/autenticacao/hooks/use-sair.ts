import { useMutation, useQueryClient } from "@tanstack/react-query";
import { sair } from "../api/autenticacao-api";

export function useSair() {
    const queryClient = useQueryClient();

    return useMutation({
        mutationFn: sair,
        onSettled: () => queryClient.clear(),
    });
}
