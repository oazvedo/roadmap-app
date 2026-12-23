import { Cartao } from "@/compartilhado/componentes/Cartao";
import type { ResumoBloqueios } from "../tipos";

type PropsResumoDosBloqueios = {
    resumo: ResumoBloqueios;
};

export function ResumoDosBloqueios({ resumo }: PropsResumoDosBloqueios) {
    const { openTotal, resolvedTotal, periodDays, notesInPeriod, currentPhaseTasks } = resumo;
    const notas = notesInPeriod === 1 ? "1 nota" : `${notesInPeriod} notas`;
    const tarefas = currentPhaseTasks === 1 ? "1 tarefa" : `${currentPhaseTasks} tarefas`;

    return (
        <Cartao>
            <dl className="flex gap-10">
                <Total nome="Abertos" valor={openTotal} />
                <Total nome="Resolvidos" valor={resolvedTotal} />
            </dl>
            <p className="text-md text-tertiary">
                Últimos {periodDays} dias: {notas} e {tarefas} na fase atual.
            </p>
        </Cartao>
    );
}

function Total({ nome, valor }: { nome: string; valor: number }) {
    return (
        <div className="flex flex-col-reverse">
            <dt className="text-sm text-tertiary">{nome}</dt>
            <dd className="font-display text-pagina font-extrabold text-primary">{valor}</dd>
        </div>
    );
}
