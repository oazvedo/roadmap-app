import { Button } from "@/components/base/buttons/button";
import { formatarData } from "../datas";
import type { Nota } from "../tipos";

type PropsItemDaNota = {
    nota: Nota;
    /** Há texto não salvo em outra nota: abrir esta o perderia. */
    estaBloqueada: boolean;
    aoEditar: (nota: Nota) => void;
};

export function ItemDaNota({ nota, estaBloqueada, aoEditar }: PropsItemDaNota) {
    const idDaData = `data-${nota.id}`;

    return (
        <div className="flex flex-col gap-2">
            <div className="flex items-center justify-between gap-3">
                <time id={idDaData} dateTime={nota.noteDate} className="text-sm font-semibold text-tertiary">
                    {formatarData(nota.noteDate)}
                </time>
                <Button color="tertiary" size="md" data-editar={nota.id} aria-describedby={idDaData} isDisabled={estaBloqueada} onClick={() => aoEditar(nota)}>
                    Editar
                </Button>
            </div>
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
        </div>
    );
}
