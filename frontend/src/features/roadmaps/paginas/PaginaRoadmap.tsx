import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { Button } from "@/components/base/buttons/button";
import { FaseDaTrilha } from "../componentes/FaseDaTrilha";
import { LinhaDeFases } from "../componentes/LinhaDeFases";
import { RoadmapVazio } from "../componentes/RoadmapVazio";
import { useRoadmapMaisRecente } from "../hooks/use-roadmap-mais-recente";
import { resumirDuracao } from "../resumo";
import type { Roadmap } from "../tipos";

export function PaginaRoadmap() {
    const consulta = useRoadmapMaisRecente();

    function aoTentarNovamente() {
        consulta.refetch();
    }

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Carregando o roadmap..." />;
    }
    if (consulta.isError) {
        return <EstadoErro titulo="Não foi possível carregar o roadmap" mensagem={consulta.error.message} aoTentarNovamente={aoTentarNovamente} />;
    }
    if (consulta.data === null) {
        return <RoadmapVazio />;
    }
    return <Trilha roadmap={consulta.data} />;
}

type PropsTrilha = {
    roadmap: Roadmap;
};

function Trilha({ roadmap }: PropsTrilha) {
    return (
        <div className="flex flex-col gap-5">
            <section className="flex flex-wrap items-center gap-x-10 gap-y-6 rounded-[34px] bg-noite px-7 py-8 text-white sm:px-10">
                <div className="flex flex-1 basis-[260px] flex-col items-start gap-2.5">
                    <h1 className="font-display text-pagina font-extrabold wrap-anywhere">
                        {roadmap.currentRole} para {roadmap.targetRole}
                    </h1>
                    <p className="text-md text-texto-noite">Rascunho com {resumirDuracao(roadmap)}.</p>
                    <Button color="noite" size="md" href="/roadmap/novo" className="mt-2.5">
                        Criar outro roadmap
                    </Button>
                </div>
                <div className="hidden min-w-0 flex-1 basis-[360px] sm:block">
                    <LinhaDeFases totalDeFases={roadmap.phases.length} />
                </div>
            </section>
            <ol className="flex flex-col gap-3.5">
                {roadmap.phases.map((fase, indice) => (
                    <FaseDaTrilha key={fase.id} fase={fase} ehUltima={indice === roadmap.phases.length - 1} />
                ))}
            </ol>
        </div>
    );
}
