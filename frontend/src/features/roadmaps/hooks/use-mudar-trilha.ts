import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { CHAVE_BLOQUEIOS } from "@/features/bloqueios";
import { comTarefaMudada } from "../andamento";
import { aceitarFase, concluirFase, mudarStatusTarefa, rejeitarFase, reordenarFases } from "../api/roadmaps-api";
import type { Roadmap, StatusTarefa } from "../tipos";
import { CHAVE_ESCOLHA, chaveDoRoadmap } from "./use-roadmap";

export type MudancaDeFase =
    | { tipo: "aceitar"; faseId: string; arquivarAtivo: boolean }
    | { tipo: "concluir" | "rejeitar"; faseId: string }
    | { tipo: "mover"; faseId: string; novaOrdem: string[] };
export type MudancaNaTrilha = MudancaDeFase | { tipo: "tarefa"; tarefaId: string; status: StatusTarefa };

const TITULOS_DA_FALHA: Record<MudancaNaTrilha["tipo"], string> = {
    aceitar: "A fase não foi aceita",
    concluir: "A fase não foi concluída",
    rejeitar: "A fase não foi rejeitada",
    mover: "A ordem não foi salva",
    tarefa: "A tarefa não foi salva",
};
const PRIMEIRO_STATUS_DO_SERVIDOR = 500;

export function useMudarTrilha(roadmapId: string) {
    const queryClient = useQueryClient();
    const chave = chaveDoRoadmap(roadmapId);
    const chaveDaMudanca = chaveDaMudancaNaTrilha(roadmapId);

    const mutacao = useMutation<Roadmap, ErroApi, MudancaNaTrilha>({
        mutationKey: chaveDaMudanca,
        // Uma por vez, na ordem dos cliques.
        scope: { id: chaveDaMudanca.join() },
        mutationFn: (mudanca) => enviar(roadmapId, mudanca),
        onMutate: marcarNaTela,
        onSuccess: aoSalvar,
        onError: aoFalhar,
    });

    // A caixa responde ao clique sem esperar a API.
    async function marcarNaTela(mudanca: MudancaNaTrilha) {
        await queryClient.cancelQueries({ queryKey: chave });
        if (mudanca.tipo === "tarefa") {
            queryClient.setQueryData<Roadmap>(chave, (roadmap) => roadmap && comTarefaMudada(roadmap, mudanca.tarefaId, mudanca.status));
        }
    }

    function aoSalvar(roadmap: Roadmap, mudanca: MudancaNaTrilha) {
        // Com outras na fila, a resposta desta ainda não tem os cliques seguintes.
        if (queryClient.isMutating({ mutationKey: chaveDaMudanca }) === 1) {
            queryClient.setQueryData(chave, roadmap);
        }
        // Concluir uma tarefa resolve o bloqueio dela (RF-06).
        if (mudanca.tipo === "tarefa") {
            queryClient.invalidateQueries({ queryKey: CHAVE_BLOQUEIOS });
        } else {
            queryClient.invalidateQueries({ queryKey: CHAVE_ESCOLHA });
        }
    }

    function aoFalhar(erro: ErroApi, mudanca: MudancaNaTrilha) {
        queryClient.invalidateQueries({ queryKey: chave });
        if (pedeConfirmacao(erro)) {
            return;
        }
        const podeRepetir = erro.status === undefined || erro.status >= PRIMEIRO_STATUS_DO_SERVIDOR;
        mostrarToast({
            tipo: "erro",
            titulo: TITULOS_DA_FALHA[mudanca.tipo],
            detalhe: erro.message,
            acao: podeRepetir ? { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(mudanca) } : undefined,
        });
    }

    return mutacao;
}

/** Todas as mudanças de um roadmap entram na mesma fila. */
export function chaveDaMudancaNaTrilha(roadmapId: string) {
    return ["mudar-trilha", roadmapId];
}

/** Outro roadmap está ativo: a pessoa precisa confirmar que ele vai ser arquivado. */
export function pedeConfirmacao(erro: ErroApi | null): boolean {
    return erro?.codigo === "active_roadmap_exists";
}

function enviar(roadmapId: string, mudanca: MudancaNaTrilha): Promise<Roadmap> {
    switch (mudanca.tipo) {
        case "aceitar":
            return aceitarFase(roadmapId, mudanca.faseId, mudanca.arquivarAtivo);
        case "concluir":
            return concluirFase(roadmapId, mudanca.faseId);
        case "rejeitar":
            return rejeitarFase(roadmapId, mudanca.faseId);
        case "mover":
            return reordenarFases(roadmapId, mudanca.novaOrdem);
        case "tarefa":
            return mudarStatusTarefa(roadmapId, mudanca.tarefaId, mudanca.status);
    }
}
