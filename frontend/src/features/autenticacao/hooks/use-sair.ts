import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { apagarTodasAsRespostas } from "@/compartilhado/armazenamento/respostas-guardadas";
import { limparToasts, mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { sair } from "../api/autenticacao-api";

export function useSair() {
    const queryClient = useQueryClient();

    function aoTerminar(_dados: void | undefined, erro: ErroApi | null) {
        queryClient.clear();
        apagarTodasAsRespostas();
        limparToasts();
        mostrarToast(erro ? { tipo: "erro", titulo: "Não foi possível sair", detalhe: erro.message } : { tipo: "sucesso", titulo: "Você saiu da sua conta" });
    }

    return useMutation<void, ErroApi>({ mutationFn: sair, onSettled: aoTerminar });
}
