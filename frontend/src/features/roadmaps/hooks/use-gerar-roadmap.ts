import { useRef } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosGerarRoadmap, gerarRoadmap } from "../api/roadmaps-api";
import { resumirDuracao } from "../resumo";
import type { PedidoRoadmap, Roadmap } from "../tipos";
import { CHAVE_ROADMAPS } from "./use-roadmap";

export function useGerarRoadmap() {
    const queryClient = useQueryClient();
    const mutacao = useMutation<Roadmap, ErroApi, DadosGerarRoadmap>({
        mutationFn: gerarRoadmap,
        onSuccess: avisarRoadmapCriado,
        // Também no erro: um cancelamento tardio pode ter deixado o roadmap salvo.
        onSettled: () => queryClient.invalidateQueries({ queryKey: CHAVE_ROADMAPS }),
    });
    const controlador = useRef<AbortController>(null);

    function gerar(pedido: PedidoRoadmap) {
        enviar(pedido, crypto.randomUUID());
    }

    // Mesma chave: se a resposta se perdeu no caminho, o servidor devolve o roadmap já criado.
    function tentarDeNovo() {
        if (mutacao.variables) {
            enviar(mutacao.variables.pedido, mutacao.variables.chaveIdempotencia);
        }
    }

    function cancelar() {
        controlador.current?.abort();
        mutacao.reset();
    }

    function enviar(pedido: PedidoRoadmap, chaveIdempotencia: string) {
        controlador.current = new AbortController();
        mutacao.mutate({ pedido, chaveIdempotencia, sinal: controlador.current.signal });
    }

    return { gerar, tentarDeNovo, cancelar, estaGerando: mutacao.isPending, erro: mutacao.error, roadmap: mutacao.data };
}

function avisarRoadmapCriado(roadmap: Roadmap) {
    mostrarToast({
        tipo: "sucesso",
        titulo: "Roadmap criado",
        detalhe: `${resumirDuracao(roadmap)}.`,
        acao: { texto: "Ver roadmap", para: `/roadmap/${roadmap.id}` },
    });
}
