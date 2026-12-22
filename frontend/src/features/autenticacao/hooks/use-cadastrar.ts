import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosCadastrar, cadastrar } from "../api/autenticacao-api";
import type { Usuario } from "../tipos";
import { CHAVE_USUARIO_ATUAL } from "./use-usuario-atual";

export function useCadastrar() {
    const queryClient = useQueryClient();

    return useMutation<Usuario, ErroApi, DadosCadastrar>({
        mutationFn: cadastrar,
        onSuccess: (usuario) => {
            queryClient.setQueryData(CHAVE_USUARIO_ATUAL, usuario);
            mostrarToast({ tipo: "sucesso", titulo: "Conta criada", detalhe: "Agora configure a sua chave de IA." });
        },
    });
}
