import { CampoSelecao } from "@/compartilhado/componentes/CampoSelecao";
import { useMudarStatusSkill } from "../hooks/use-mudar-status-skill";
import type { Skill, StatusSkill } from "../tipos";

const OPCOES_DE_STATUS: { valor: StatusSkill; texto: string }[] = [
    { valor: "missing", texto: "Faltante" },
    { valor: "in_progress", texto: "Em andamento" },
    { valor: "mastered", texto: "Dominada" },
];

type PropsCartaoSkill = {
    skill: Skill;
};

export function CartaoSkill({ skill }: PropsCartaoSkill) {
    const { name, category, status, progress } = skill;
    const { mudar, estaMudando } = useMudarStatusSkill(skill);

    function aoEscolherStatus(valor: string) {
        if (!estaMudando) {
            mudar(valor as StatusSkill);
        }
    }

    return (
        <article className="flex flex-col gap-3 rounded-[26px] bg-primary px-7 py-5">
            <div className="flex flex-wrap items-end justify-between gap-3">
                <div className="flex min-w-0 flex-col gap-0.5">
                    <h3 className="font-display text-cartao font-bold wrap-anywhere text-primary">{name}</h3>
                    {category && <p className="text-sm text-tertiary">{category}</p>}
                </div>
                <CampoSelecao rotulo={`Status de ${name}`} valor={status} opcoes={OPCOES_DE_STATUS} aoMudar={aoEscolherStatus} />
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
