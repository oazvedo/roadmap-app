import { type QueryClient, useMutation, useQueryClient } from "@tanstack/react-query";
import { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosCriarNota, criarNota, excluirNota } from "../api/notas-api";
import type { Nota } from "../tipos";
import { CHAVE_NOTAS } from "./use-notas";

export function useExcluirNota(aoExcluir: () => void) {
    const queryClient = useQueryClient();
    const mutacao = useMutation<void, ErroApi, Nota>({
        mutationFn: apagar,
        onSuccess: aoTerminar,
        onError: aoFalhar,
    });

    function apagar(nota: Nota) {
        return excluirNota(nota.id);
    }

    async function aoTerminar(_nada: void, nota: Nota) {
        await queryClient.invalidateQueries({ queryKey: CHAVE_NOTAS });
        const dados = dadosParaRecriar(nota);
        mostrarToast({
            tipo: "sucesso",
            titulo: "Nota excluída",
            acao: { texto: "Desfazer", aoAcionar: () => desfazerExclusao(queryClient, dados) },
        });
        aoExcluir();
    }

    function aoFalhar(erro: ErroApi, nota: Nota) {
        const acao = { texto: "Tentar de novo", aoAcionar: () => mutacao.mutate(nota) };
        mostrarToast({ tipo: "erro", titulo: "A nota não foi excluída", detalhe: erro.message, acao });
    }

    return { excluir: mutacao.mutate, estaExcluindo: mutacao.isPending };
}

// A API não restaura: a nota é criada de novo, com o mesmo texto, data e tarefas.
function dadosParaRecriar(nota: Nota): DadosCriarNota {
    const taskIds = nota.tasks.map((tarefa) => tarefa.id);
    return { entrada: { content: nota.content, noteDate: nota.noteDate, taskIds }, chaveIdempotencia: crypto.randomUUID() };
}

// Fora do componente: o aviso continua na tela depois que a pessoa sai do diário.
async function desfazerExclusao(queryClient: QueryClient, dados: DadosCriarNota) {
    try {
        await criarNota(dados);
        await queryClient.invalidateQueries({ queryKey: CHAVE_NOTAS });
    } catch (erro) {
        let proximos = dados;
        // A tarefa deixou de existir: o texto volta sem os vínculos, para não se perder.
        if (erro instanceof ErroApi && erro.codigo === "task_not_found") {
            proximos = { entrada: { ...dados.entrada, taskIds: [] }, chaveIdempotencia: crypto.randomUUID() };
        }
        const acao = { texto: "Tentar de novo", aoAcionar: () => desfazerExclusao(queryClient, proximos) };
        mostrarToast({ tipo: "erro", titulo: "A nota não voltou", detalhe: erro instanceof Error ? erro.message : undefined, acao });
    }
}
