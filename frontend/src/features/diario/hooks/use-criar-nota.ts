import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { fecharToast, mostrarToast } from "@/compartilhado/toasts/fila-toasts";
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
        const acao = { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(dados) };
        avisoDaFalha.current = mostrarToast({ tipo: "erro", titulo: "A nota não foi salva", detalhe: erro.message, acao });
    }

    // A mesma nota repete a chave: se só a resposta se perdeu, o servidor devolve a que já criou.
    function salvar(entrada: EntradaNota) {
        // O "Tentar de novo" antigo gravaria a versão anterior como uma segunda nota.
        if (avisoDaFalha.current !== null) {
            fecharToast(avisoDaFalha.current);
        }
        const anterior = mutacao.variables;
        const repetida = mutacao.isError && anterior !== undefined && saoIguais(anterior.entrada, entrada);
        mutacao.mutate({ entrada, chaveIdempotencia: repetida ? anterior.chaveIdempotencia : crypto.randomUUID() });
    }

    return { salvar, estaSalvando: mutacao.isPending };
}

function saoIguais(uma: EntradaNota, outra: EntradaNota): boolean {
    return uma.content === outra.content && uma.noteDate === outra.noteDate;
}
