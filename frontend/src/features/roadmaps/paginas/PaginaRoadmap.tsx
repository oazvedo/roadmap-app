import { Link, useParams } from "react-router";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { RoadmapVazio } from "../componentes/RoadmapVazio";
import { TrilhaDoRoadmap } from "../componentes/TrilhaDoRoadmap";
import { ContextoDetalheDaTarefa, type DetalheDaTarefa } from "../detalhe-da-tarefa";
import { useEscolhaRoadmap } from "../hooks/use-roadmap";

type PropsPaginaRoadmap = {
    detalheDaTarefa: DetalheDaTarefa;
};

export function PaginaRoadmap({ detalheDaTarefa }: PropsPaginaRoadmap) {
    return (
        <ContextoDetalheDaTarefa value={detalheDaTarefa}>
            <ConteudoDaPagina />
        </ContextoDetalheDaTarefa>
    );
}

function ConteudoDaPagina() {
    const { id } = useParams();

    if (id) {
        return (
            <div className="flex flex-col gap-5">
                <TrilhaDoRoadmap key={id} roadmapId={id} />
            </div>
        );
    }
    return <RoadmapPrincipal />;
}

function RoadmapPrincipal() {
    const { data: escolha, isPending, error, refetch } = useEscolhaRoadmap();

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando o roadmap..." />;
    }
    if (!escolha) {
        return <EstadoErro titulo="Não foi possível carregar o roadmap" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    if (escolha.idPrincipal === null) {
        return <RoadmapVazio />;
    }
    return (
        <div className="flex flex-col gap-5">
            {escolha.idRascunho && <AvisoRascunho rascunhoId={escolha.idRascunho} />}
            <TrilhaDoRoadmap roadmapId={escolha.idPrincipal} />
        </div>
    );
}

type PropsAvisoRascunho = {
    rascunhoId: string;
};

function AvisoRascunho({ rascunhoId }: PropsAvisoRascunho) {
    return (
        <p className="flex flex-wrap items-center justify-between gap-x-6 rounded-[26px] bg-primary px-7 py-2.5 text-md text-primary">
            Você também tem um rascunho para revisar.
            <Link
                to={`/roadmap/${rascunhoId}`}
                className="flex min-h-11 items-center rounded font-semibold text-brand-secondary outline-focus-ring focus-visible:outline-3 focus-visible:outline-offset-2"
            >
                Ver o rascunho
            </Link>
        </p>
    );
}
