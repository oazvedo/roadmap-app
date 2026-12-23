import { keepPreviousData, useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import type { Pagina } from "@/compartilhado/api/pagina";
import { listarNotas } from "../api/notas-api";
import type { Nota } from "../tipos";

export const CHAVE_NOTAS = ["notas"];

export function useNotas(numeroDaPagina: number, tarefaId?: string) {
    return useQuery<Pagina<Nota>, ErroApi>({
        queryKey: [...CHAVE_NOTAS, numeroDaPagina, tarefaId],
        queryFn: () => listarNotas(numeroDaPagina, tarefaId),
        placeholderData: keepPreviousData,
    });
}
