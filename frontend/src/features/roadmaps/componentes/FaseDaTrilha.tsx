import { cx } from "@/utils/cx";
import { foiAceita } from "../andamento";
import type { Fase, Skill, StatusFase } from "../tipos";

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
};

export function FaseDaTrilha({ fase, proxima }: PropsFaseDaTrilha) {
    const aceita = foiAceita(fase);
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
                className={cx(
                    "flex min-w-0 flex-1 flex-col gap-4 rounded-[26px] border-2 px-5 py-6 text-md sm:px-7",
                    aceita ? "border-transparent bg-primary" : "border-dashed border-primary",
                )}
            >
                <header>
                    <div className="flex flex-wrap justify-between gap-x-4 gap-y-1">
                        <h2 className="font-display text-cartao font-bold text-primary">{fase.title}</h2>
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
                <details>
                    <summary className="w-fit cursor-pointer rounded font-semibold text-brand-secondary outline-focus-ring focus-visible:outline-3 focus-visible:outline-offset-2">
                        Ver as {fase.tasks.length} tarefas
                    </summary>
                    <ul className="mt-2 flex list-disc flex-col gap-1.5 pl-5 text-primary">
                        {fase.tasks.map((tarefa) => (
                            <li key={tarefa.id}>
                                {tarefa.title}
                                {!tarefa.isRequired && <span className="text-tertiary"> (opcional)</span>}
                            </li>
                        ))}
                    </ul>
                </details>
            </article>
        </li>
    );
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
