import { skipToken, useQuery } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { estaEmCurso } from "../andamento";
import { buscarRoadmap } from "../api/roadmaps-api";
import type { Roadmap, Tarefa } from "../tipos";
import { chaveDoRoadmap, useEscolhaRoadmap } from "./use-roadmap";

/** As tarefas abertas e concluídas das fases em curso do roadmap ativo. */
export function useTarefasEmCurso() {
    const escolha = useEscolhaRoadmap();
    const id = escolha.data?.idPrincipal;
    const roadmap = useQuery<Roadmap, ErroApi>({ queryKey: chaveDoRoadmap(id ?? ""), queryFn: id ? () => buscarRoadmap(id) : skipToken });

    function tentarNovamente() {
        if (id) {
            roadmap.refetch();
        } else {
            escolha.refetch();
        }
    }

    return {
        tarefas: id === null ? [] : roadmap.data && ligaveisDoAtivo(roadmap.data),
        estaCarregando: escolha.isLoading || roadmap.isLoading,
        tentarNovamente,
    };
}

function ligaveisDoAtivo(roadmap: Roadmap): Tarefa[] {
    const tarefas: Tarefa[] = [];
    if (roadmap.status !== "active") {
        return tarefas;
    }
    for (const fase of roadmap.phases) {
        if (estaEmCurso(fase)) {
            tarefas.push(...fase.tasks.filter((tarefa) => tarefa.status !== "skipped"));
        }
    }
    return tarefas;
}
