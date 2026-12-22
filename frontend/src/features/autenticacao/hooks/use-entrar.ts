import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosEntrar, entrar } from "../api/autenticacao-api";
import type { Usuario } from "../tipos";
import { CHAVE_USUARIO_ATUAL } from "./use-usuario-atual";

export function useEntrar() {
    const queryClient = useQueryClient();

    return useMutation<Usuario, ErroApi, DadosEntrar>({
        mutationFn: entrar,
        onSuccess: (usuario) => {
            queryClient.setQueryData(CHAVE_USUARIO_ATUAL, usuario);
            mostrarToast({ tipo: "sucesso", titulo: "Você entrou na sua conta" });
        },
    });
}
