import type { Fase, Skill } from "../tipos";

type PropsFaseDaTrilha = {
    fase: Fase;
    ehUltima: boolean;
};

export function FaseDaTrilha({ fase, ehUltima }: PropsFaseDaTrilha) {
    const duracao = fase.estimatedWeeks === null ? "" : `, ${fase.estimatedWeeks} semanas`;

    return (
        <li className="relative flex gap-3 sm:gap-5">
            {!ehUltima && <span aria-hidden="true" className="absolute top-14 -bottom-3.5 left-[17px] border-l-6 border-dotted border-primary" />}
            <span
                aria-hidden="true"
                className="relative mt-4 flex size-10 shrink-0 items-center justify-center rounded-full border-3 border-dotted border-primary bg-secondary font-display text-lg font-bold text-tertiary"
            >
                {fase.order}
            </span>
            <article className="flex min-w-0 flex-1 flex-col gap-4 rounded-[26px] border-2 border-dashed border-primary px-5 py-6 text-md sm:px-7">
                <header>
                    <div className="flex flex-wrap justify-between gap-x-4 gap-y-1">
                        <h2 className="font-display text-cartao font-bold text-primary">{fase.title}</h2>
                        <span className="text-tertiary">Proposta{duracao}</span>
                    </div>
                    <p className="text-tertiary">{fase.objective}</p>
                </header>
                <div className="grid gap-4 sm:grid-cols-3">
                    <Coluna titulo="Tópicos" itens={fase.topics} />
                    <Coluna titulo="Skills" itens={nomesDasSkills(fase.skills, "technical")} />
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
