import type { Skill, StatusSkill } from "../tipos";

const NOMES_DO_STATUS: Record<StatusSkill, string> = { missing: "Faltante", in_progress: "Em andamento", mastered: "Dominada" };

type PropsCartaoSkill = {
    skill: Skill;
};

export function CartaoSkill({ skill }: PropsCartaoSkill) {
    const { name, category, status, progress } = skill;

    return (
        <article className="flex flex-col gap-3 rounded-[26px] bg-primary px-7 py-5">
            <div className="flex flex-col gap-0.5">
                <h3 className="font-display text-cartao font-bold wrap-anywhere text-primary">{name}</h3>
                <p className="text-sm text-tertiary">
                    {NOMES_DO_STATUS[status]}
                    {category && ` · ${category}`}
                </p>
            </div>
            <div className="flex items-center gap-3">
                <div
                    role="progressbar"
                    aria-label={`Progresso de ${name}`}
                    aria-valuenow={progress}
                    aria-valuemin={0}
                    aria-valuemax={100}
                    className="h-2 flex-1 overflow-hidden rounded-full bg-neutral-300"
                >
                    <div className="h-full rounded-full bg-brand-solid" style={{ width: `${progress}%` }} />
                </div>
                <span className="w-11 text-right text-sm text-tertiary">{progress}%</span>
            </div>
        </article>
    );
}
