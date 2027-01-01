import { useState } from "react";
import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { CampoSelecao } from "@/compartilhado/componentes/CampoSelecao";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { faseAtual, useEscolhaRoadmap, useRoadmap } from "@/features/roadmaps";
import { SkillsDaFase } from "../componentes/SkillsDaFase";
import { SkillsVazias } from "../componentes/SkillsVazias";

export function PaginaSkills() {
    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Skills" apoio="O que cada fase do seu roadmap desenvolve." />
            <Conteudo />
        </div>
    );
}

function Conteudo() {
    const { data: escolha, isPending, error, refetch } = useEscolhaRoadmap();

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando o roadmap..." />;
    }
    if (!escolha) {
        return <EstadoErro titulo="Não foi possível carregar o roadmap" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }
    if (escolha.idPrincipal === null) {
        return <SkillsVazias />;
    }
    return <SkillsDoRoadmap roadmapId={escolha.idPrincipal} />;
}

function SkillsDoRoadmap({ roadmapId }: { roadmapId: string }) {
    const [faseEscolhida, setFaseEscolhida] = useState<string>();
    const { data: roadmap, isPending, error, refetch } = useRoadmap(roadmapId);

    if (isPending) {
        return <EstadoCarregando mensagem="Carregando as fases..." />;
    }
    if (!roadmap) {
        return <EstadoErro titulo="Não foi possível carregar as fases" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
    }

    const padrao = faseAtual(roadmap.phases) ?? roadmap.phases[0];
    const faseId = faseEscolhida ?? padrao.id;
    const opcoes = roadmap.phases.map((fase) => ({ valor: fase.id, texto: `Fase ${fase.order}: ${fase.title}` }));

    return (
        <>
            <CampoSelecao rotulo="Fase" valor={faseId} opcoes={opcoes} aoMudar={setFaseEscolhida} />
            {/* A chave volta a lista para a primeira página ao trocar de fase. */}
            <SkillsDaFase key={faseId} roadmapId={roadmapId} faseId={faseId} />
        </>
    );
}
