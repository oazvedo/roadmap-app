import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { fecharToast, mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { CHAVE_ROADMAPS } from "@/features/roadmaps";
import { atualizarNota } from "../api/notas-api";
import type { EntradaNota, Nota } from "../tipos";
import { CHAVE_NOTAS } from "./use-notas";

export type DadosAtualizarNota = { id: string; entrada: EntradaNota };

export function useAtualizarNota(aoAtualizar: (nota: Nota, dados: DadosAtualizarNota) => void) {
    const queryClient = useQueryClient();
    const mutacao = useMutation<Nota, ErroApi, DadosAtualizarNota>({
        mutationFn: enviar,
        onSuccess: aoSalvar,
        onError: aoFalhar,
    });
    const avisoDaFalha = useRef<number>(null);

    function enviar({ id, entrada }: DadosAtualizarNota) {
        return atualizarNota(id, entrada);
    }

    async function aoSalvar(nota: Nota, dados: DadosAtualizarNota) {
        // Espera a lista nova, para a versão antiga não piscar na tela.
        await queryClient.invalidateQueries({ queryKey: CHAVE_NOTAS });
        mostrarToast({ tipo: "sucesso", titulo: "Nota salva" });
        aoAtualizar(nota, dados);
    }

    function aoFalhar(erro: ErroApi, dados: DadosAtualizarNota) {
        let acao: { texto: string; aoAcionar: () => void } | undefined = { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(dados) };
        // Repetir falharia de novo: o que sumiu precisa sair da tela.
        if (erro.codigo === "task_not_found") {
            queryClient.invalidateQueries({ queryKey: CHAVE_ROADMAPS });
            acao = undefined;
        }
        if (erro.codigo === "note_not_found") {
            queryClient.invalidateQueries({ queryKey: CHAVE_NOTAS });
            acao = undefined;
        }
        avisoDaFalha.current = mostrarToast({ tipo: "erro", titulo: "A nota não foi salva", detalhe: erro.message, acao });
    }

    // O "Tentar de novo" antigo gravaria uma versão que a pessoa já mudou ou descartou.
    function esquecerFalha() {
        if (avisoDaFalha.current !== null) {
            fecharToast(avisoDaFalha.current);
        }
    }

    /** Resolve com `false` quando a nota não foi salva. */
    function salvar(dados: DadosAtualizarNota): Promise<boolean> {
        esquecerFalha();
        return mutacao.mutateAsync(dados).then(
            () => true,
            () => false,
        );
    }

    return { salvar, esquecerFalha, estaSalvando: mutacao.isPending };
}
