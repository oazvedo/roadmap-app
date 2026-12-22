import { Button } from "@/components/base/buttons/button";
import { Checkbox } from "@/components/base/checkbox/checkbox";
import { cx } from "@/utils/cx";
import { estaAberta, resumirTarefas } from "../andamento";
import type { StatusTarefa, Tarefa } from "../tipos";

type PropsTarefasDaFase = {
    tarefas: Tarefa[];
    aoMudar: (tarefaId: string, status: StatusTarefa) => void;
};

export function TarefasDaFase({ tarefas, aoMudar }: PropsTarefasDaFase) {
    return (
        <section className="flex flex-col gap-2">
            <h3 className="font-body font-semibold tracking-normal text-tertiary">Tarefas</h3>
            <PontosDasTarefas tarefas={tarefas} />
            <ul className="flex flex-col divide-y divide-secondary">
                {tarefas.map((tarefa) => (
                    <LinhaDaTarefa key={tarefa.id} tarefa={tarefa} aoMudar={(status) => aoMudar(tarefa.id, status)} />
                ))}
            </ul>
        </section>
    );
}

type PropsPontosDasTarefas = {
    tarefas: Tarefa[];
};

function PontosDasTarefas({ tarefas }: PropsPontosDasTarefas) {
    const atual = tarefas.find(estaAberta);

    return (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-primary">
            <div aria-hidden="true" className="flex flex-wrap gap-1.5">
                {tarefas.map((tarefa) => (
                    <span
                        key={tarefa.id}
                        className={cx(
                            "size-3.5 rounded-full transition-colors duration-[220ms]",
                            tarefa.status === "done" && "bg-brand-solid",
                            tarefa.status === "skipped" && "border-2 border-primary",
                            estaAberta(tarefa) && "bg-quaternary",
                            tarefa === atual && "border-3 border-brand-solid bg-ceu",
                        )}
                    />
                ))}
            </div>
            <p>{resumirTarefas(tarefas)}</p>
        </div>
    );
}

type PropsLinhaDaTarefa = {
    tarefa: Tarefa;
    aoMudar: (status: StatusTarefa) => void;
};

function LinhaDaTarefa({ tarefa, aoMudar }: PropsLinhaDaTarefa) {
    const foiDispensada = tarefa.status === "skipped";

    function aoMarcar(marcada: boolean) {
        aoMudar(marcada ? "done" : "todo");
    }

    function aoDispensarOuRetomar() {
        aoMudar(foiDispensada ? "todo" : "skipped");
    }

    return (
        <li className="flex flex-col pb-1 sm:flex-row sm:items-center sm:justify-between sm:gap-3 sm:pb-0">
            <Checkbox
                size="md"
                className="min-h-11 flex-1 cursor-pointer py-2.5"
                isSelected={tarefa.status === "done"}
                onChange={aoMarcar}
                label={
                    <>
                        <span className={cx("transition-colors duration-[220ms]", foiDispensada ? "text-tertiary line-through" : "text-primary")}>
                            {tarefa.title}
                        </span>
                        {!tarefa.isRequired && <span className="text-tertiary"> (opcional)</span>}
                        {foiDispensada && <span className="text-tertiary"> (dispensada)</span>}
                    </>
                }
            />
            {tarefa.status !== "done" && (
                <Button
                    color="tertiary"
                    size="md"
                    className="-mt-1.5 ml-2.5 self-start sm:mt-0 sm:-mr-4 sm:ml-0 sm:self-auto"
                    aria-label={`${foiDispensada ? "Retomar" : "Dispensar"}: ${tarefa.title}`}
                    onClick={aoDispensarOuRetomar}
                >
                    {foiDispensada ? "Retomar" : "Dispensar"}
                </Button>
            )}
        </li>
    );
}
