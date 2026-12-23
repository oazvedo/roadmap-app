import { useEffect, useRef } from "react";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Paginas } from "@/compartilhado/componentes/Paginas";
import type { EdicaoDeNota } from "../hooks/use-edicao-de-nota";
import { useNotas } from "../hooks/use-notas";
import type { Nota } from "../tipos";
import { DiarioVazio } from "./DiarioVazio";
import { EdicaoDaNota } from "./EdicaoDaNota";
import { ItemDaNota } from "./ItemDaNota";

type PropsNotasAnteriores = {
    numeroDaPagina: number;
    aoMudarPagina: (numeroDaPagina: number) => void;
    controle: EdicaoDeNota;
};

export function NotasAnteriores({ numeroDaPagina, aoMudarPagina, controle }: PropsNotasAnteriores) {
    const { data: pagina, isPending, isPlaceholderData, error, refetch } = useNotas(numeroDaPagina);
    const regiao = useFocoAoFecharEdicao(controle.edicao?.nota.id);
    // Excluir a última nota de uma página a deixa além do fim.
    const paginaQueSobrou = pagina && !isPlaceholderData && pagina.items.length === 0 && pagina.totalPages > 0 ? pagina.totalPages : undefined;

    useEffect(() => {
        if (paginaQueSobrou) {
            aoMudarPagina(paginaQueSobrou);
        }
    }, [paginaQueSobrou, aoMudarPagina]);

    function conteudo() {
        if (isPending) {
            return <EstadoCarregando mensagem="Carregando as notas..." />;
        }
        if (!pagina) {
            return <EstadoErro titulo="Não foi possível carregar as notas" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
        }
        if (pagina.totalItems === 0 && !controle.edicao) {
            return <DiarioVazio />;
        }
        return null;
    }

    const aviso = conteudo();
    // A nota em edição aparece mesmo que a lista tenha mudado de página ou falhado.
    const notas = [...(pagina?.items ?? [])];
    const emEdicao = controle.edicao?.nota;
    if (emEdicao && !notas.some((nota) => nota.id === emEdicao.id)) {
        notas.unshift(emEdicao);
    }

    return (
        <div ref={regiao} tabIndex={-1} className="flex flex-col gap-3 outline-none">
            {aviso}
            {notas.length > 0 && <ListaNotas notas={notas} estaTrocando={isPlaceholderData} controle={controle} />}
            {pagina && <Paginas rotulo="Páginas das notas" pagina={pagina} estaTrocando={isPlaceholderData} aoMudarPagina={aoMudarPagina} />}
        </div>
    );
}

/** Ao fechar a edição, o foco volta ao "Editar" da nota; se ela sumiu, à lista. */
function useFocoAoFecharEdicao(idEmEdicao: string | undefined) {
    const regiao = useRef<HTMLDivElement>(null);
    const anterior = useRef<string>(undefined);

    useEffect(() => {
        const fechada = anterior.current;
        anterior.current = idEmEdicao;
        // Quem já está em outro campo não é interrompido.
        if (!fechada || idEmEdicao || document.activeElement !== document.body) {
            return;
        }
        const botao = regiao.current?.querySelector<HTMLElement>(`[data-editar="${fechada}"]`);
        (botao ?? regiao.current)?.focus();
    }, [idEmEdicao]);

    return regiao;
}

type PropsListaNotas = {
    notas: Nota[];
    estaTrocando: boolean;
    controle: EdicaoDeNota;
};

function ListaNotas({ notas, estaTrocando, controle }: PropsListaNotas) {
    return (
        <section aria-labelledby="notas-anteriores" aria-busy={estaTrocando} className="flex flex-col gap-3">
            <h2 id="notas-anteriores" className="px-2 font-display text-cartao font-bold text-primary">
                Notas anteriores
            </h2>
            <ul className="flex flex-col gap-3">
                {notas.map((nota) => (
                    <li key={nota.id} className="rounded-[26px] bg-primary px-7 py-5">
                        {controle.edicao?.nota.id === nota.id ? (
                            <EdicaoDaNota controle={controle} />
                        ) : (
                            <ItemDaNota nota={nota} estaBloqueada={controle.temMudancas} aoEditar={controle.abrir} />
                        )}
                    </li>
                ))}
            </ul>
        </section>
    );
}
