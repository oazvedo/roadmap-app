import { useId } from "react";
import { Button } from "@/components/base/buttons/button";
import { useTarefaDaSugestao } from "../hooks/use-tarefa-da-sugestao";
import type { Bloqueio } from "../tipos";

const MAXIMO_DE_TAREFAS_DA_FASE = 15;

type Sugestao = Bloqueio["suggestions"][number];

type PropsProximosPassos = {
    bloqueio: Bloqueio;
    /** Indefinido enquanto o resumo não chega. */
    tarefasDaFase?: number;
};

export function ProximosPassos({ bloqueio, tarefasDaFase }: PropsProximosPassos) {
    const idDoImpedimento = useId();
    const estaAberto = bloqueio.status === "open";
    const impedimento = estaAberto ? explicarImpedimento(tarefasDaFase) : null;
    const faltaAdicionar = bloqueio.suggestions.some((sugestao) => sugestao.taskId === null);

    return (
        <section className="flex flex-col gap-2">
            <h3 className="text-sm font-semibold text-tertiary">O que fazer agora</h3>
            <ul className="flex flex-col divide-y divide-secondary">
                {bloqueio.suggestions.map((sugestao) => (
                    <LinhaDaSugestao
                        key={sugestao.text}
                        bloqueioId={bloqueio.id}
                        sugestao={sugestao}
                        estaAberto={estaAberto}
                        idDoImpedimento={impedimento ? idDoImpedimento : null}
                    />
                ))}
            </ul>
            {impedimento && faltaAdicionar && (
                <p id={idDoImpedimento} className="text-sm text-tertiary">
                    {impedimento}
                </p>
            )}
        </section>
    );
}

// Toda fase tem ao menos uma tarefa: zero quer dizer que não há fase atual.
function explicarImpedimento(tarefasDaFase: number | undefined): string | null {
    if (tarefasDaFase === 0) {
        return "Sem fase atual no roadmap, não dá para adicionar tarefas.";
    }
    if (tarefasDaFase !== undefined && tarefasDaFase >= MAXIMO_DE_TAREFAS_DA_FASE) {
        return `A fase atual já tem ${MAXIMO_DE_TAREFAS_DA_FASE} tarefas, o máximo.`;
    }
    return null;
}

type PropsLinhaDaSugestao = {
    bloqueioId: string;
    sugestao: Sugestao;
    estaAberto: boolean;
    idDoImpedimento: string | null;
};

function LinhaDaSugestao({ bloqueioId, sugestao, estaAberto, idDoImpedimento }: PropsLinhaDaSugestao) {
    const { adicionar, desfazer, estaEnviando } = useTarefaDaSugestao(bloqueioId);
    const idDoTexto = useId();
    const { text, taskId, removable } = sugestao;
    const temAcao = estaAberto && (taskId === null || removable);
    const impedimento = taskId === null ? idDoImpedimento : null;

    function aoClicar() {
        if (taskId === null) {
            adicionar(text);
            return;
        }
        desfazer(taskId);
    }

    return (
        <li className="flex flex-col gap-2 py-3 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
            <p id={idDoTexto} className="text-md wrap-anywhere text-primary">
                {text}
            </p>
            <div className="flex shrink-0 flex-wrap items-center gap-3">
                <span role="status" className="text-sm font-semibold text-tertiary empty:hidden">
                    {taskId !== null && "Está nas tarefas"}
                </span>
                {temAcao && (
                    // O mesmo botão nos dois estados, para o foco do teclado não se perder.
                    <Button
                        color={taskId === null ? "secondary" : "tertiary"}
                        size="md"
                        className="w-full sm:w-auto motion-reduce:[&_circle]:animate-none"
                        aria-describedby={impedimento ? `${idDoTexto} ${impedimento}` : idDoTexto}
                        isDisabled={impedimento !== null}
                        isLoading={estaEnviando}
                        showTextWhileLoading
                        onClick={aoClicar}
                    >
                        {taskId === null ? "Adicionar às tarefas" : "Desfazer"}
                    </Button>
                )}
            </div>
        </li>
    );
}
