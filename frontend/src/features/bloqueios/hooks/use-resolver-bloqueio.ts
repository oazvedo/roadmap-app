import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { resolverBloqueio } from "../api/bloqueios-api";
import type { Bloqueio } from "../tipos";
import { CHAVE_BLOQUEIOS } from "./use-bloqueios";

export function useResolverBloqueio() {
    const queryClient = useQueryClient();
    const mutacao = useMutation<Bloqueio, ErroApi, string>({
        mutationFn: resolverBloqueio,
        onSuccess: atualizarBloqueios,
        onError: aoFalhar,
    });

    function atualizarBloqueios() {
        return queryClient.invalidateQueries({ queryKey: CHAVE_BLOQUEIOS });
    }

    function aoFalhar(erro: ErroApi, id: string) {
        const acao = { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(id) };
        mostrarToast({ tipo: "erro", titulo: "O bloqueio não foi marcado como resolvido", detalhe: erro.message, acao });
        atualizarBloqueios();
    }

    return { resolver: mutacao.mutate, estaResolvendo: mutacao.isPending };
}
