import { useQuery } from "@tanstack/react-query";
import { ErroApi } from "@/compartilhado/api/erro-api";
import { buscarUsuarioAtual } from "../api/autenticacao-api";

export const CHAVE_USUARIO_ATUAL = ["usuario-atual"];

const STATUS_NAO_AUTENTICADO = 401;

export function useUsuarioAtual() {
    return useQuery({ queryKey: CHAVE_USUARIO_ATUAL, queryFn: buscarUsuarioAtual });
}

export function ehNaoAutenticado(erro: unknown): boolean {
    return erro instanceof ErroApi && erro.status === STATUS_NAO_AUTENTICADO;
}
