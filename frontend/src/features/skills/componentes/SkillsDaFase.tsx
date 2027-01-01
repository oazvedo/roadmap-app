import { useResumoSkills } from "../hooks/use-skills";
import { ListaSkills } from "./ListaSkills";

type PropsSkillsDaFase = {
    roadmapId: string;
    faseId: string;
};

export function SkillsDaFase({ roadmapId, faseId }: PropsSkillsDaFase) {
    const { data: resumo } = useResumoSkills(roadmapId, faseId);

    return (
        <>
            {resumo && resumo.total > 0 && (
                <p className="rounded-[26px] bg-noite px-7 py-5 font-display text-cartao font-bold text-white">
                    {resumo.mastered} de {resumo.total} dominadas ({resumo.percentage}%)
                </p>
            )}
            <ListaSkills roadmapId={roadmapId} faseId={faseId} />
        </>
    );
}
