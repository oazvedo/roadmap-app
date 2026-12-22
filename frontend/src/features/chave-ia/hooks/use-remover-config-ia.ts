import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { removerConfigIa } from "../api/chave-ia-api";
import { CHAVE_CONFIG_IA } from "./use-config-ia";

export function useRemoverConfigIa() {
    const queryClient = useQueryClient();

    const remocao = useMutation<void, ErroApi>({
        mutationFn: removerConfigIa,
        onSuccess: aoRemover,
        onError: aoFalhar,
    });

    function aoRemover() {
        queryClient.setQueryData(CHAVE_CONFIG_IA, null);
        mostrarToast({ tipo: "sucesso", titulo: "Chave removida" });
    }

    function aoFalhar(erro: ErroApi) {
        mostrarToast({
            tipo: "erro",
            titulo: "A chave não foi removida",
            detalhe: erro.message,
            acao: { texto: "Tentar de novo", aoAcionar: () => remocao.mutate() },
        });
    }

    return remocao;
}
