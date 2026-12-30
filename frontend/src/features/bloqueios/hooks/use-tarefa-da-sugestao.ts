import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { fecharToast, mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { CHAVE_ROADMAPS } from "@/features/roadmaps";
import { adicionarTarefa, removerTarefa } from "../api/bloqueios-api";
import { CHAVE_BLOQUEIOS } from "./use-bloqueios";

/** Repetir depois destes daria o mesmo erro. */
const SEM_REPETICAO = ["phase_full", "no_current_phase", "task_in_use"];

type Adicao = { sugestao: string; chaveIdempotencia: string };

export function useTarefaDaSugestao(bloqueioId: string) {
    const queryClient = useQueryClient();
    const avisoDaFalha = useRef<number>(null);
    const adicao = useMutation<{ id: string }, ErroApi, Adicao>({
        mutationFn: enviarAdicao,
        onSuccess: aoAdicionar,
        onError: aoFalharAdicao,
    });
    const remocao = useMutation<void, ErroApi, string>({
        mutationFn: enviarRemocao,
        onSuccess: atualizarTarefas,
        onError: aoFalharRemocao,
    });

    function enviarAdicao({ sugestao, chaveIdempotencia }: Adicao) {
        return adicionarTarefa(bloqueioId, sugestao, chaveIdempotencia);
    }

    function enviarRemocao(tarefaId: string) {
        return removerTarefa(bloqueioId, tarefaId);
    }

    function atualizarTarefas() {
        const bloqueios = queryClient.invalidateQueries({ queryKey: CHAVE_BLOQUEIOS });
        const roadmaps = queryClient.invalidateQueries({ queryKey: CHAVE_ROADMAPS });
        return Promise.all([bloqueios, roadmaps]);
    }

    function aoAdicionar() {
        mostrarToast({ tipo: "sucesso", titulo: "Tarefa adicionada" });
        return atualizarTarefas();
    }

    function aoFalharAdicao(erro: ErroApi, dados: Adicao) {
        avisarFalha("A tarefa não foi adicionada", erro, () => adicao.mutate(dados));
    }

    function aoFalharRemocao(erro: ErroApi, tarefaId: string) {
        avisarFalha("A tarefa não foi removida", erro, () => remocao.mutate(tarefaId));
    }

    function avisarFalha(titulo: string, erro: ErroApi, repetir: () => void) {
        const acao = SEM_REPETICAO.includes(erro.codigo) ? undefined : { texto: "Tentar de novo", aoAcionar: repetir };
        avisoDaFalha.current = mostrarToast({ tipo: "erro", titulo, detalhe: erro.message, acao });
        // A fase ou a sugestão pode ter mudado em outro lugar.
        atualizarTarefas();
    }

    function fecharAvisoAntigo() {
        if (avisoDaFalha.current !== null) {
            fecharToast(avisoDaFalha.current);
        }
    }

    // Só a repetição de uma falha reaproveita a chave: depois de desfazer, é uma tarefa nova.
    function adicionar(sugestao: string) {
        fecharAvisoAntigo();
        const chaveAnterior = adicao.isError ? adicao.variables.chaveIdempotencia : undefined;
        adicao.mutate({ sugestao, chaveIdempotencia: chaveAnterior ?? crypto.randomUUID() });
    }

    function desfazer(tarefaId: string) {
        fecharAvisoAntigo();
        remocao.mutate(tarefaId);
    }

    return { adicionar, desfazer, estaEnviando: adicao.isPending || remocao.isPending };
}
