import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { fecharToast, mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { CHAVE_ROADMAPS } from "@/features/roadmaps";
import { type DadosCriarNota, criarNota } from "../api/notas-api";
import type { EntradaNota, Nota } from "../tipos";
import { CHAVE_NOTAS } from "./use-notas";

export function useCriarNota(aoCriar: (entrada: EntradaNota) => void) {
    const queryClient = useQueryClient();
    const mutacao = useMutation<Nota, ErroApi, DadosCriarNota>({
        mutationFn: criarNota,
        onSuccess: aoSalvar,
        onError: aoFalhar,
    });
    const avisoDaFalha = useRef<number>(null);

    function aoSalvar(_nota: Nota, { entrada }: DadosCriarNota) {
        queryClient.invalidateQueries({ queryKey: CHAVE_NOTAS });
        mostrarToast({ tipo: "sucesso", titulo: "Nota salva" });
        aoCriar(entrada);
    }

    function aoFalhar(erro: ErroApi, dados: DadosCriarNota) {
        let acao: { texto: string; aoAcionar: () => void } | undefined = { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(dados) };
        // A tarefa saiu do roadmap: repetir falharia de novo, e a lista precisa se atualizar.
        if (erro.codigo === "task_not_found") {
            queryClient.invalidateQueries({ queryKey: CHAVE_ROADMAPS });
            acao = undefined;
        }
        avisoDaFalha.current = mostrarToast({ tipo: "erro", titulo: "A nota não foi salva", detalhe: erro.message, acao });
    }

    // A mesma nota repete a chave: se só a resposta se perdeu, o servidor devolve a que já criou.
    function salvar(entrada: EntradaNota): Promise<boolean> {
        // O "Tentar de novo" antigo gravaria a versão anterior como uma segunda nota.
        if (avisoDaFalha.current !== null) {
            fecharToast(avisoDaFalha.current);
        }
        const anterior = mutacao.variables;
        const repetida = mutacao.isError && anterior !== undefined && saoIguais(anterior.entrada, entrada);
        const dados = { entrada, chaveIdempotencia: repetida ? anterior.chaveIdempotencia : crypto.randomUUID() };
        return mutacao.mutateAsync(dados).then(
            () => true,
            () => false,
        );
    }

    return { salvar, estaSalvando: mutacao.isPending };
}

function saoIguais(uma: EntradaNota, outra: EntradaNota): boolean {
    return uma.content === outra.content && uma.noteDate === outra.noteDate && uma.taskIds.join() === outra.taskIds.join();
}
