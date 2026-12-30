import { type ReactNode, useEffect, useRef } from "react";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Paginas } from "@/compartilhado/componentes/Paginas";
import { useBloqueios } from "../hooks/use-bloqueios";
import type { StatusBloqueio } from "../tipos";
import { CartaoBloqueio } from "./CartaoBloqueio";

type PropsListaBloqueios = {
    status: StatusBloqueio;
    numeroDaPagina: number;
    aoMudarPagina: (numeroDaPagina: number) => void;
    vazio: ReactNode;
    tarefasDaFase?: number;
};

export function ListaBloqueios({ status, numeroDaPagina, aoMudarPagina, vazio, tarefasDaFase }: PropsListaBloqueios) {
    const { data: pagina, isPending, isPlaceholderData, error, refetch } = useBloqueios(status, numeroDaPagina);
    const regiao = useFocoQuandoSomeUm(pagina?.totalItems);
    // Resolver o último de uma página a deixa além do fim.
    const passouDoFim = pagina && !isPlaceholderData && pagina.items.length === 0 && numeroDaPagina > 1;
    const ultimaPagina = pagina?.totalPages;

    useEffect(() => {
        if (passouDoFim) {
            aoMudarPagina(Math.max(ultimaPagina ?? 1, 1));
        }
    }, [passouDoFim, ultimaPagina, aoMudarPagina]);

    function conteudo() {
        if (isPending) {
            return <EstadoCarregando mensagem="Carregando os bloqueios..." />;
        }
        if (!pagina) {
            return <EstadoErro titulo="Não foi possível carregar os bloqueios" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
        }
        if (pagina.totalItems === 0) {
            return vazio;
        }
        return (
            <>
                <ul className="flex flex-col gap-3" aria-busy={isPlaceholderData}>
                    {pagina.items.map((bloqueio) => (
                        <li key={bloqueio.id}>
                            <CartaoBloqueio bloqueio={bloqueio} tarefasDaFase={tarefasDaFase} />
                        </li>
                    ))}
                </ul>
                <Paginas rotulo="Páginas dos bloqueios" pagina={pagina} estaTrocando={isPlaceholderData} aoMudarPagina={aoMudarPagina} />
            </>
        );
    }

    return (
        <div ref={regiao} tabIndex={-1} className="flex flex-col gap-3 outline-none">
            {conteudo()}
        </div>
    );
}

/** O cartão resolvido sai da tela junto com o foco, que passa para a lista. */
function useFocoQuandoSomeUm(total: number | undefined) {
    const regiao = useRef<HTMLDivElement>(null);
    const anterior = useRef(total);

    useEffect(() => {
        const antes = anterior.current;
        anterior.current = total;
        if (antes !== undefined && total !== undefined && total < antes && document.activeElement === document.body) {
            regiao.current?.focus();
        }
    }, [total]);

    return regiao;
}
