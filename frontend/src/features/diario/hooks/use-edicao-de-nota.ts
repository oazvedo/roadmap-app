import { useState } from "react";
import { useTarefasEmCurso } from "@/features/roadmaps";
import { dataLocal } from "../datas";
import { marcadasNaLista, opcoesDeTarefa } from "../tarefas";
import type { Nota } from "../tipos";
import { type ErrosNota, validarNota } from "../validacao";
import { type DadosAtualizarNota, useAtualizarNota } from "./use-atualizar-nota";

export type RascunhoDaNota = {
    conteudo: string;
    data: string;
    tarefaIds: string[];
};

type Edicao = RascunhoDaNota & { nota: Nota };

/** Uma nota em edição por vez. Fica na página para o texto não se perder quando a lista muda. */
export function useEdicaoDeNota() {
    const [edicao, setEdicao] = useState<Edicao | null>(null);
    const [erros, setErros] = useState<ErrosNota>({});
    const tarefasEmCurso = useTarefasEmCurso();
    const atualizacao = useAtualizarNota(aoAtualizar);
    const temMudancas = edicao !== null && mudou(edicao);

    function abrir(nota: Nota) {
        atualizacao.esquecerFalha();
        setErros({});
        setEdicao({ nota, conteudo: nota.content, data: nota.noteDate, tarefaIds: idsDasTarefas(nota) });
    }

    function fechar() {
        atualizacao.esquecerFalha();
        setEdicao(null);
    }

    function mudar(campos: Partial<RascunhoDaNota>) {
        setEdicao((atual) => atual && { ...atual, ...campos });
    }

    // O que foi escrito depois do envio continua aberto.
    function aoAtualizar(salva: Nota, { id, entrada }: DadosAtualizarNota) {
        setEdicao((atual) => {
            if (atual?.nota.id !== id) {
                return atual;
            }
            const intacta = atual.conteudo.trim() === entrada.content && atual.data === entrada.noteDate && saoAsMesmas(atual.tarefaIds, entrada.taskIds);
            return intacta ? null : { ...atual, nota: salva };
        });
    }

    async function salvar(): Promise<boolean> {
        if (!edicao || atualizacao.estaSalvando) {
            return false;
        }
        const opcoes = opcoesDeTarefa(tarefasEmCurso.tarefas ?? [], edicao.nota.tasks);
        const entrada = { content: edicao.conteudo.trim(), noteDate: edicao.data, taskIds: marcadasNaLista(opcoes, edicao.tarefaIds) };
        const encontrados = validarNota(entrada, dataLocal(new Date()));
        setErros(encontrados);
        if (Object.keys(encontrados).length > 0) {
            return false;
        }
        return atualizacao.salvar({ id: edicao.nota.id, entrada });
    }

    return { edicao, erros, temMudancas, tarefasEmCurso, estaSalvando: atualizacao.estaSalvando, abrir, fechar, mudar, salvar };
}

export type EdicaoDeNota = ReturnType<typeof useEdicaoDeNota>;

function idsDasTarefas(nota: Nota): string[] {
    return nota.tasks.map((tarefa) => tarefa.id);
}

function mudou({ nota, conteudo, data, tarefaIds }: Edicao): boolean {
    return conteudo.trim() !== nota.content || data !== nota.noteDate || !saoAsMesmas(tarefaIds, idsDasTarefas(nota));
}

function saoAsMesmas(umas: string[], outras: string[]): boolean {
    return [...umas].sort().join() === [...outras].sort().join();
}
