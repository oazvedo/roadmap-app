import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosRegenerarFase, regenerarFase } from "../api/roadmaps-api";
import type { Fase, Roadmap } from "../tipos";
import { chaveDoRoadmap } from "./use-roadmap";

/** Fora da fila das outras mudanças: a geração demora, e a pessoa pode continuar usando a trilha. */
export function useRegenerarFase(roadmapId: string, fase: Fase) {
    const queryClient = useQueryClient();
    const chave = chaveDoRoadmap(roadmapId);
    const controlador = useRef<AbortController>(null);

    const mutacao = useMutation<Roadmap, ErroApi, DadosRegenerarFase>({
        mutationFn: (dados) => regenerarFase(roadmapId, fase.id, dados),
        onSuccess: (roadmap) => {
            queryClient.setQueryData(chave, roadmap);
            mostrarToast({ tipo: "sucesso", titulo: `Nova versão da fase ${fase.order} pronta` });
        },
        // Também no erro: um cancelamento tardio pode ter deixado a versão nova salva.
        onSettled: () => {
            queryClient.invalidateQueries({ queryKey: chave });
        },
    });

    function regenerar(instrucao: string, aoTerminar: () => void) {
        controlador.current = new AbortController();
        const dados = { instrucao, chaveIdempotencia: escolherChave(instrucao), sinal: controlador.current.signal };
        mutacao.mutate(dados, { onSuccess: aoTerminar });
    }

    // Mesmo pedido, mesma chave: se a resposta se perdeu no caminho, o servidor não gera outra vez.
    function escolherChave(instrucao: string): string {
        const anterior = mutacao.variables;
        return anterior?.instrucao === instrucao ? anterior.chaveIdempotencia : crypto.randomUUID();
    }

    function cancelar() {
        controlador.current?.abort();
        mutacao.reset();
    }

    return { regenerar, cancelar, estaGerando: mutacao.isPending, erro: mutacao.error };
}
