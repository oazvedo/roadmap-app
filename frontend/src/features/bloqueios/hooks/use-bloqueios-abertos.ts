import { useQuery } from "@tanstack/react-query";
import { listarBloqueios } from "../api/bloqueios-api";
import { CHAVE_BLOQUEIOS } from "./use-bloqueios";

/** O total vem da própria listagem (RF-13). Sem resposta, o menu fica sem número. */
export function useBloqueiosAbertos(estaAtivo: boolean): number | undefined {
    const consulta = useQuery({
        queryKey: [...CHAVE_BLOQUEIOS, "abertos"],
        queryFn: () => listarBloqueios("open", 1, 1),
        enabled: estaAtivo,
    });
    return consulta.data?.totalItems;
}
