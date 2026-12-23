import { useState } from "react";
import { useTarefasEmCurso } from "@/features/roadmaps";
import { dataLocal } from "../datas";
import { marcadasNaLista } from "../tarefas";
import type { EntradaNota } from "../tipos";
import { type ErrosNota, validarNota } from "../validacao";
import { useCriarNota } from "./use-criar-nota";

/** O rascunho da nota nova. Fica na página para o aviso de saída saber dele. */
export function useNovaNota(aoSalvar: () => void) {
    const [conteudo, setConteudo] = useState("");
    // Sem escolha, vale o dia de hoje, mesmo que ele vire com a tela aberta.
    const [dataEscolhida, setDataEscolhida] = useState<string>();
    const [selecionadas, setSelecionadas] = useState<string[]>([]);
    const [erros, setErros] = useState<ErrosNota>({});
    const tarefasEmCurso = useTarefasEmCurso();
    const criacao = useCriarNota(aoCriar);
    const data = dataEscolhida ?? dataLocal(new Date());

    function aoCriar(salva: EntradaNota) {
        // O que foi escrito depois do envio fica na tela.
        setConteudo((atual) => (atual.trim() === salva.content ? "" : atual));
        setDataEscolhida((atual) => (atual === salva.noteDate ? undefined : atual));
        setSelecionadas((atuais) => (marcadasNaLista(tarefasEmCurso.tarefas ?? [], atuais).join() === salva.taskIds.join() ? [] : atuais));
        aoSalvar();
    }

    /** Resolve com `false` quando a nota não foi salva. */
    async function salvar(): Promise<boolean> {
        if (criacao.estaSalvando) {
            return false;
        }
        const taskIds = marcadasNaLista(tarefasEmCurso.tarefas ?? [], selecionadas);
        const entrada = { content: conteudo.trim(), noteDate: data, taskIds };
        const encontrados = validarNota(entrada, dataLocal(new Date()));
        setErros(encontrados);
        if (Object.keys(encontrados).length > 0) {
            return false;
        }
        return criacao.salvar(entrada);
    }

    return {
        conteudo,
        data,
        selecionadas,
        erros,
        tarefasEmCurso,
        // Só o texto conta: data ou tarefas sem texto não são uma nota.
        temMudancas: conteudo.trim() !== "",
        estaSalvando: criacao.estaSalvando,
        mudarConteudo: setConteudo,
        mudarData: setDataEscolhida,
        mudarTarefas: setSelecionadas,
        salvar,
    };
}

export type NovaNota = ReturnType<typeof useNovaNota>;
