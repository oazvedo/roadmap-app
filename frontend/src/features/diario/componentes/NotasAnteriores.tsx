import type { Pagina } from "@/compartilhado/api/pagina";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Button } from "@/components/base/buttons/button";
import { formatarData } from "../datas";
import { useNotas } from "../hooks/use-notas";
import type { Nota } from "../tipos";
import { DiarioVazio } from "./DiarioVazio";

type PropsNotasAnteriores = {
    numeroDaPagina: number;
    aoMudarPagina: (numeroDaPagina: number) => void;
};

export function NotasAnteriores({ numeroDaPagina, aoMudarPagina }: PropsNotasAnteriores) {
    const { data: pagina, isPending, isPlaceholderData, error, refetch } = useNotas(numeroDaPagina);

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando as notas..." />;
    }
    if (!pagina) {
        return <EstadoErro titulo="Não foi possível carregar as notas" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    if (pagina.totalItems === 0) {
        return <DiarioVazio />;
    }
    return <ListaNotas pagina={pagina} estaTrocando={isPlaceholderData} aoMudarPagina={aoMudarPagina} />;
}

type PropsListaNotas = {
    pagina: Pagina<Nota>;
    estaTrocando: boolean;
    aoMudarPagina: (numeroDaPagina: number) => void;
};

function ListaNotas({ pagina, estaTrocando, aoMudarPagina }: PropsListaNotas) {
    return (
        <section aria-labelledby="notas-anteriores" aria-busy={estaTrocando} className="flex flex-col gap-3">
            <h2 id="notas-anteriores" className="px-2 font-display text-cartao font-bold text-primary">
                Notas anteriores
            </h2>
            <ul className="flex flex-col gap-3">
                {pagina.items.map((nota) => (
                    <li key={nota.id} className="flex flex-col gap-2 rounded-[26px] bg-primary px-7 py-5">
                        <time dateTime={nota.noteDate} className="text-sm font-semibold text-tertiary">
                            {formatarData(nota.noteDate)}
                        </time>
                        <p className="text-md wrap-anywhere whitespace-pre-wrap text-primary">{nota.content}</p>
                        {nota.tasks.length > 0 && (
                            <ul aria-label="Tarefas desta nota" className="flex flex-wrap gap-1.5">
                                {nota.tasks.map((tarefa) => (
                                    <li key={tarefa.id} className="rounded-xl bg-secondary px-3 py-1 text-sm wrap-anywhere text-secondary">
                                        {tarefa.title}
                                    </li>
                                ))}
                            </ul>
                        )}
                    </li>
                ))}
            </ul>
            {pagina.totalPages > 1 && (
                <nav aria-label="Páginas das notas" className="flex flex-wrap items-center justify-between gap-2.5">
                    <Button color="secondary" size="md" isDisabled={estaTrocando || pagina.page <= 1} onClick={() => aoMudarPagina(pagina.page - 1)}>
                        Anterior
                    </Button>
                    <span className="text-sm text-tertiary">
                        Página {pagina.page} de {pagina.totalPages}
                    </span>
                    <Button
                        color="secondary"
                        size="md"
                        isDisabled={estaTrocando || pagina.page >= pagina.totalPages}
                        onClick={() => aoMudarPagina(pagina.page + 1)}
                    >
                        Próxima
                    </Button>
                </nav>
            )}
        </section>
    );
}
