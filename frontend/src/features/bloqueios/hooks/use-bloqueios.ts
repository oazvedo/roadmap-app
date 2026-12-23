import { useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import type { Pagina } from "@/compartilhado/api/pagina";
import { listarBloqueios } from "../api/bloqueios-api";
import type { Bloqueio, StatusBloqueio } from "../tipos";

export const CHAVE_BLOQUEIOS = ["bloqueios"];
const TAMANHO_DA_PAGINA = 20;

export function useBloqueios(status: StatusBloqueio, numeroDaPagina: number) {
    return useQuery<Pagina<Bloqueio>, ErroApi>({
        queryKey: [...CHAVE_BLOQUEIOS, "lista", status, numeroDaPagina],
        queryFn: () => listarBloqueios(status, numeroDaPagina, TAMANHO_DA_PAGINA),
        // Só a página anterior do mesmo filtro fica na tela: abertos não aparecem em "Resolvidos".
        placeholderData: (anterior, consultaAnterior) => (consultaAnterior?.queryKey[2] === status ? anterior : undefined),
    });
}
