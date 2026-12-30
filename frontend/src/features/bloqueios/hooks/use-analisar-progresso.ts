import { type MutationState, useMutation, useMutationState, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { analisarProgresso } from "../api/bloqueios-api";
import type { MotivoSemAnalise, ResultadoAnalise } from "../tipos";
import { CHAVE_BLOQUEIOS } from "./use-bloqueios";

const CHAVE_ANALISE = ["analise-de-bloqueios"];
const MOTIVOS: string[] = ["not_enough_notes", "no_active_roadmap", "ai_key_required"] satisfies MotivoSemAnalise[];

type Analise = MutationState<ResultadoAnalise, ErroApi, string>;

export function ehMotivoSemAnalise(erro: ErroApi): boolean {
    return MOTIVOS.includes(erro.codigo);
}

export function useAnalisarProgresso() {
    const queryClient = useQueryClient();
    const { mutate } = useMutation<ResultadoAnalise, ErroApi, string>({
        mutationKey: CHAVE_ANALISE,
        mutationFn: analisarProgresso,
        onSuccess: atualizarBloqueios,
        onError: aoFalhar,
    });
    // Lida do cache: a análise continua em andamento para quem sai da página e volta.
    const tentativas = useMutationState({
        filters: { mutationKey: CHAVE_ANALISE },
        select: (mutacao) => mutacao.state as Analise,
    });
    const ultima = tentativas.at(-1);

    function atualizarBloqueios() {
        return queryClient.invalidateQueries({ queryKey: CHAVE_BLOQUEIOS });
    }

    function aoFalhar(erro: ErroApi) {
        if (ehMotivoSemAnalise(erro)) {
            queryClient.invalidateQueries({ queryKey: [...CHAVE_BLOQUEIOS, "resumo"] });
        }
    }

    // Depois de uma falha, a chave se repete: se só a resposta se perdeu, não há segunda análise.
    function analisar() {
        const chaveAnterior = ultima?.status === "error" ? ultima.variables : undefined;
        mutate(chaveAnterior ?? crypto.randomUUID());
    }

    return {
        analisar,
        estaAnalisando: ultima?.status === "pending",
        erro: ultima?.error ?? null,
        resultado: ultima?.data,
    };
}
