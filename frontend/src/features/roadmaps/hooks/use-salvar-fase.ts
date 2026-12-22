import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { editarFase, escreverFase } from "../api/roadmaps-api";
import type { ConteudoFase, Roadmap } from "../tipos";
import { chaveDaMudancaNaTrilha } from "./use-mudar-trilha";
import { chaveDoRoadmap } from "./use-roadmap";

type DadosSalvarFase = {
    conteudo: ConteudoFase;
    /** Ausente quando a pessoa escreve no lugar de uma fase rejeitada. */
    versao?: string;
};

/** A falha fica no formulário, com o que a pessoa digitou. */
export function useSalvarFase(roadmapId: string, faseId: string) {
    const queryClient = useQueryClient();
    const chave = chaveDoRoadmap(roadmapId);
    const chaveDaMudanca = chaveDaMudancaNaTrilha(roadmapId);

    return useMutation<Roadmap, ErroApi, DadosSalvarFase>({
        mutationKey: chaveDaMudanca,
        scope: { id: chaveDaMudanca.join() },
        mutationFn: ({ conteudo, versao }) =>
            versao === undefined ? escreverFase(roadmapId, faseId, conteudo) : editarFase(roadmapId, faseId, conteudo, versao),
        onMutate: () => queryClient.cancelQueries({ queryKey: chave }),
        onSuccess: (roadmap) => {
            queryClient.setQueryData(chave, roadmap);
            mostrarToast({ tipo: "sucesso", titulo: "Fase atualizada" });
        },
        onError: () => queryClient.invalidateQueries({ queryKey: chave }),
    });
}

export function mudouEmOutraAba(erro: ErroApi | null): boolean {
    return erro?.codigo === "phase_changed";
}
