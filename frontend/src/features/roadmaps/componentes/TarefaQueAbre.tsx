import { type ReactNode, useContext, useId, useState } from "react";
import { ChevronDown } from "@untitledui/icons";
import { cx } from "@/utils/cx";
import { ContextoDetalheDaTarefa } from "../detalhe-da-tarefa";

type PropsTarefaQueAbre = {
    tarefaId: string;
    /** O título da tarefa; clicar nele abre o detalhe logo abaixo. */
    titulo: ReactNode;
    idDoTitulo?: string;
    antes?: ReactNode;
    depois?: ReactNode;
};

export function TarefaQueAbre({ tarefaId, titulo, idDoTitulo, antes, depois }: PropsTarefaQueAbre) {
    const [estaAberta, setEstaAberta] = useState(false);
    const mostrarDetalhe = useContext(ContextoDetalheDaTarefa);
    const idDoDetalhe = useId();

    return (
        <>
            <div className="flex flex-wrap items-center gap-x-3">
                {antes}
                <button
                    type="button"
                    aria-expanded={estaAberta}
                    aria-controls={estaAberta ? idDoDetalhe : undefined}
                    onClick={() => setEstaAberta(!estaAberta)}
                    className="flex min-h-11 min-w-0 flex-1 basis-40 cursor-pointer items-center gap-2 rounded text-left outline-focus-ring focus-visible:outline-3"
                >
                    <span id={idDoTitulo} className="min-w-0 wrap-anywhere">
                        {titulo}
                    </span>
                    <ChevronDown aria-hidden="true" className={cx("size-4 shrink-0 text-tertiary", estaAberta && "rotate-180")} />
                </button>
                {depois}
            </div>
            {estaAberta && (
                <div id={idDoDetalhe} data-entrada="bloco" className="mb-2 rounded-2xl bg-secondary px-4 py-3">
                    {mostrarDetalhe(tarefaId)}
                </div>
            )}
        </>
    );
}
