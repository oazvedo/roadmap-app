import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { useRoadmap } from "../hooks/use-roadmap";
import { FaixaDoRoadmap } from "./FaixaDoRoadmap";
import { FaseDaTrilha } from "./FaseDaTrilha";

type PropsTrilhaDoRoadmap = {
    roadmapId: string;
};

export function TrilhaDoRoadmap({ roadmapId }: PropsTrilhaDoRoadmap) {
    const { data: roadmap, isPending, error, refetch } = useRoadmap(roadmapId);

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando o roadmap..." />;
    }
    if (!roadmap) {
        return <EstadoErro titulo="Não foi possível carregar o roadmap" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    return (
        <>
            <FaixaDoRoadmap roadmap={roadmap} />
            <ol className="flex flex-col gap-3.5">
                {roadmap.phases.map((fase, indice) => (
                    <FaseDaTrilha key={fase.id} fase={fase} proxima={roadmap.phases[indice + 1]} />
                ))}
            </ol>
        </>
    );
}
