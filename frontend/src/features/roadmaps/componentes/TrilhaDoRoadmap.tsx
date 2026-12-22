import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { type MudancaDeFase, pedeConfirmacao, useMudarTrilha } from "../hooks/use-mudar-trilha";
import { useRoadmap } from "../hooks/use-roadmap";
import type { Fase, Roadmap, StatusTarefa } from "../tipos";
import { AcoesDaFase, type EstadoDaAcao } from "./AcoesDaFase";
import { FaixaDoRoadmap } from "./FaixaDoRoadmap";
import { FaseDaTrilha, focarFase } from "./FaseDaTrilha";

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
    return <Trilha roadmap={roadmap} />;
}

type PropsTrilha = {
    roadmap: Roadmap;
};

function Trilha({ roadmap }: PropsTrilha) {
    const mudar = useMudarTrilha(roadmap.id);

    function aoMudarTarefa(tarefaId: string, status: StatusTarefa) {
        mudar.mutate({ tipo: "tarefa", tarefaId, status });
    }

    function mudarFase(mudanca: MudancaDeFase) {
        mudar.mutate(mudanca, { onSuccess: () => focarFase(mudanca.faseId) });
    }

    function aoCancelar(faseId: string) {
        mudar.reset();
        focarFase(faseId);
    }

    function estadoDaAcao(fase: Fase): EstadoDaAcao {
        const mudanca = mudar.variables;
        if (!mudanca || mudanca.tipo === "tarefa" || mudanca.faseId !== fase.id) {
            return "parada";
        }
        if (mudar.isPending) {
            return "enviando";
        }
        return pedeConfirmacao(mudar.error) ? "confirmando" : "parada";
    }

    const estaArquivado = roadmap.status === "archived";

    return (
        <>
            <FaixaDoRoadmap roadmap={roadmap} />
            <ol className="flex flex-col gap-3.5">
                {roadmap.phases.map((fase, indice) => (
                    <FaseDaTrilha key={fase.id} fase={fase} proxima={roadmap.phases[indice + 1]} aoMudarTarefa={estaArquivado ? undefined : aoMudarTarefa}>
                        {!estaArquivado && (
                            <AcoesDaFase
                                fase={fase}
                                anterior={roadmap.phases[indice - 1]}
                                estado={estadoDaAcao(fase)}
                                aoAceitar={(arquivarAtivo) => mudarFase({ tipo: "aceitar", faseId: fase.id, arquivarAtivo })}
                                aoCancelar={() => aoCancelar(fase.id)}
                                aoConcluir={() => mudarFase({ tipo: "concluir", faseId: fase.id })}
                            />
                        )}
                    </FaseDaTrilha>
                ))}
            </ol>
        </>
    );
}
