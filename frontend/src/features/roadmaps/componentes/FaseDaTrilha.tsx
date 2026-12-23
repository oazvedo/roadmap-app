import { type ReactNode, useState } from "react";
import { cx } from "@/utils/cx";
import { estaEmCurso, foiAceita } from "../andamento";
import type { Fase, Skill, StatusFase, StatusTarefa, Tarefa } from "../tipos";
import { TarefaQueAbre } from "./TarefaQueAbre";
import { TarefasDaFase } from "./TarefasDaFase";

const NOMES_DOS_STATUS: Record<StatusFase, string> = {
    proposed: "Proposta",
    accepted: "Aceita",
    in_progress: "Em andamento",
    completed: "Concluída",
    rejected: "Rejeitada",
};

type PropsFaseDaTrilha = {
    fase: Fase;
    proxima?: Fase;
    /** Só as fases em curso, de um roadmap que não foi arquivado, têm tarefas para marcar. */
    aoMudarTarefa?: (tarefaId: string, status: StatusTarefa) => void;
    /** No lugar do conteúdo, enquanto a pessoa edita a fase. */
    formulario?: ReactNode;
    /** As ações da fase. */
    children?: ReactNode;
};

export function FaseDaTrilha({ fase, proxima, aoMudarTarefa, formulario, children }: PropsFaseDaTrilha) {
    const aceita = foiAceita(fase);
    // Só anima quem foi concluída com a tela aberta, não as que já chegaram assim.
    const [statusAoAbrir] = useState(fase.status);
    const acabouDeConcluir = fase.status === "completed" && statusAoAbrir !== "completed";
    const duracao = fase.estimatedWeeks === null ? "" : `, ${fase.estimatedWeeks} semanas`;

    return (
        <li className="relative flex gap-3 sm:gap-5">
            {proxima && <LigacaoComAProxima ehContinua={foiAceita(proxima)} />}
            <span
                aria-hidden="true"
                className={cx(
                    "relative mt-4 flex size-10 shrink-0 items-center justify-center rounded-full font-display text-lg font-bold",
                    aceita ? "bg-brand-solid text-white" : "border-3 border-dotted border-primary bg-secondary text-tertiary",
                )}
            >
                {fase.order}
            </span>
            <article
                data-entrada={acabouDeConcluir ? "concluida" : undefined}
                className={cx(
                    "flex min-w-0 flex-1 flex-col gap-4 rounded-[26px] border-2 px-5 py-6 text-md transition-colors duration-[360ms] sm:px-7",
                    aceita ? "border-transparent bg-primary" : "border-dashed border-primary",
                )}
            >
                {formulario ? (
                    <div data-entrada="bloco" className="flex flex-col gap-4">
                        {formulario}
                    </div>
                ) : (
                    <>
                        <header>
                            <div className="flex flex-wrap justify-between gap-x-4 gap-y-1">
                                <h2 id={idDoTitulo(fase.id)} tabIndex={-1} className="font-display text-cartao font-bold text-primary outline-none">
                                    {fase.title}
                                </h2>
                                <span className="text-tertiary">
                                    {NOMES_DOS_STATUS[fase.status]}
                                    {duracao}
                                </span>
                            </div>
                            <p className="text-tertiary">{fase.objective}</p>
                        </header>
                        <div className="grid gap-4 sm:grid-cols-3">
                            <Coluna titulo="Tópicos" itens={fase.topics} />
                            <Coluna titulo="Skills" itens={nomesDasSkills(fase.skills, "hard")} />
                            <Coluna titulo="Soft skills" itens={nomesDasSkills(fase.skills, "soft")} />
                        </div>
                        {aoMudarTarefa && estaEmCurso(fase) ? (
                            <TarefasDaFase tarefas={fase.tasks} aoMudar={aoMudarTarefa} />
                        ) : (
                            <TarefasRecolhidas fase={fase} />
                        )}
                        {children}
                    </>
                )}
            </article>
        </li>
    );
}

/** Para quando o botão que a pessoa usou some da tela. */
export function focarFase(faseId: string) {
    document.getElementById(idDoTitulo(faseId))?.focus();
}

function idDoTitulo(faseId: string): string {
    return `fase-${faseId}`;
}

type PropsTarefasRecolhidas = {
    fase: Fase;
};

function TarefasRecolhidas({ fase }: PropsTarefasRecolhidas) {
    return (
        <details>
            <summary className="w-fit cursor-pointer rounded font-semibold text-brand-secondary outline-focus-ring focus-visible:outline-3 focus-visible:outline-offset-2">
                {rotuloDasTarefas(fase.tasks.length)}
            </summary>
            <ul data-entrada="bloco" className="mt-2 flex list-disc flex-col pl-5 text-primary">
                {fase.tasks.map((tarefa) => (
                    <li key={tarefa.id}>
                        <TarefaQueAbre
                            tarefaId={tarefa.id}
                            titulo={
                                <>
                                    {tarefa.title}
                                    <span className="text-tertiary">{complementoDaTarefa(tarefa)}</span>
                                </>
                            }
                        />
                    </li>
                ))}
            </ul>
        </details>
    );
}

function rotuloDasTarefas(quantidade: number): string {
    return quantidade === 1 ? "Ver a tarefa" : `Ver as ${quantidade} tarefas`;
}

function complementoDaTarefa(tarefa: Tarefa): string {
    if (tarefa.status === "done") {
        return " (concluída)";
    }
    if (tarefa.status === "skipped") {
        return " (dispensada)";
    }
    return tarefa.isRequired ? "" : " (opcional)";
}

type PropsLigacaoComAProxima = {
    ehContinua: boolean;
};

function LigacaoComAProxima({ ehContinua }: PropsLigacaoComAProxima) {
    return (
        <span
            aria-hidden="true"
            className={cx(
                "absolute top-14 -bottom-3.5 left-[17px] border-l-6",
                ehContinua ? "border-solid border-brand-solid" : "border-dotted border-primary",
            )}
        />
    );
}

type PropsColuna = {
    titulo: string;
    itens: string[];
};

function Coluna({ titulo, itens }: PropsColuna) {
    return (
        <section>
            <h3 className="mb-1.5 font-body font-semibold tracking-normal text-tertiary">{titulo}</h3>
            <ul className="text-primary">
                {itens.map((item) => (
                    <li key={item}>{item}</li>
                ))}
            </ul>
        </section>
    );
}

function nomesDasSkills(skills: Skill[], tipo: Skill["kind"]): string[] {
    const nomes: string[] = [];
    for (const skill of skills) {
        if (skill.kind === tipo) {
            nomes.push(skill.name);
        }
    }
    return nomes;
}
