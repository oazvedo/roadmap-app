import { useState } from "react";
import { Link } from "react-router";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Paginas } from "@/compartilhado/componentes/Paginas";
import { formatarData } from "../datas";
import { useNotas } from "../hooks/use-notas";

type PropsNotasDaTarefa = {
    tarefaId: string;
};

export function NotasDaTarefa({ tarefaId }: PropsNotasDaTarefa) {
    const [numeroDaPagina, setNumeroDaPagina] = useState(1);
    const { data: pagina, isPending, isPlaceholderData, error, refetch } = useNotas(numeroDaPagina, tarefaId);

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando as notas..." />;
    }
    if (!pagina) {
        return <EstadoErro titulo="Não foi possível carregar as notas" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    if (pagina.totalItems === 0) {
        return (
            <p className="text-tertiary">
                Nenhuma nota ligada a esta tarefa.{" "}
                <Link
                    to="/diario"
                    className="rounded font-semibold text-brand-secondary outline-focus-ring focus-visible:outline-3 focus-visible:outline-offset-2"
                >
                    Escrever no diário
                </Link>
            </p>
        );
    }
    return (
        <div aria-busy={isPlaceholderData} className="flex flex-col gap-3">
            <ul aria-label="Notas desta tarefa" className="flex flex-col gap-3">
                {pagina.items.map((nota) => (
                    <li key={nota.id} className="flex flex-col gap-1">
                        <time dateTime={nota.noteDate} className="text-sm font-semibold text-tertiary">
                            {formatarData(nota.noteDate)}
                        </time>
                        <p className="wrap-anywhere whitespace-pre-wrap text-primary">{nota.content}</p>
                    </li>
                ))}
            </ul>
            <Paginas rotulo="Páginas das notas" pagina={pagina} estaTrocando={isPlaceholderData} aoMudarPagina={setNumeroDaPagina} />
        </div>
    );
}
