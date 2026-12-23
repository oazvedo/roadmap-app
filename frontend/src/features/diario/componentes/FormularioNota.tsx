import { type FormEvent, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { TextField } from "react-aria-components";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { HintText } from "@/components/base/input/hint-text";
import { InputBase } from "@/components/base/input/input";
import { Label } from "@/components/base/input/label";
import { useTarefasEmCurso } from "@/features/roadmaps";
import { dataLocal } from "../datas";
import { useCriarNota } from "../hooks/use-criar-nota";
import type { EntradaNota } from "../tipos";
import { type ErrosNota, MAXIMO_CONTEUDO_NOTA, validarNota } from "../validacao";
import { TarefasDaNota } from "./TarefasDaNota";

type PropsFormularioNota = {
    aoSalvar: () => void;
};

export function FormularioNota({ aoSalvar }: PropsFormularioNota) {
    const formulario = useRef<HTMLFormElement>(null);
    const [conteudo, setConteudo] = useState("");
    // Sem escolha, vale o dia de hoje, mesmo que ele vire com a tela aberta.
    const [dataEscolhida, setDataEscolhida] = useState<string>();
    const [selecionadas, setSelecionadas] = useState<string[]>([]);
    const [erros, setErros] = useState<ErrosNota>({});
    const tarefasEmCurso = useTarefasEmCurso();
    const { salvar, estaSalvando } = useCriarNota(aoCriar);
    const hoje = dataLocal(new Date());
    const data = dataEscolhida ?? hoje;

    function aoCriar(salva: EntradaNota) {
        // O que foi escrito depois do envio fica na tela.
        setConteudo((atual) => (atual.trim() === salva.content ? "" : atual));
        setDataEscolhida((atual) => (atual === salva.noteDate ? undefined : atual));
        setSelecionadas((atuais) => (marcadasNaLista(atuais).join() === salva.taskIds.join() ? [] : atuais));
        aoSalvar();
    }

    // Na ordem da lista, e sem o que deixou de ser oferecido.
    function marcadasNaLista(marcadas: string[]): string[] {
        const ids: string[] = [];
        for (const tarefa of tarefasEmCurso.tarefas ?? []) {
            if (marcadas.includes(tarefa.id)) {
                ids.push(tarefa.id);
            }
        }
        return ids;
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        if (estaSalvando) {
            return;
        }
        const entrada = { content: conteudo.trim(), noteDate: data, taskIds: marcadasNaLista(selecionadas) };
        const encontrados = validarNota(entrada, dataLocal(new Date()));
        flushSync(() => setErros(encontrados));
        if (Object.keys(encontrados).length === 0) {
            salvar(entrada);
            return;
        }
        formulario.current?.querySelector<HTMLElement>("[aria-invalid=true]")?.focus();
    }

    return (
        <form
            ref={formulario}
            noValidate
            aria-label="Nova nota"
            onSubmit={aoEnviar}
            className="flex flex-col items-start gap-5 rounded-[26px] bg-primary px-7 py-6.5 [&_textarea]:min-h-40"
        >
            <CampoTextoLongo rotulo="Sua nota" maxLength={MAXIMO_CONTEUDO_NOTA} value={conteudo} onChange={setConteudo} erro={erros.conteudo} />
            <TextField value={data} onChange={setDataEscolhida} isInvalid={Boolean(erros.data)} className="flex w-full flex-col gap-1.5 sm:max-w-60">
                <Label>Data</Label>
                <InputBase type="date" max={hoje} />
                {erros.data && <HintText isInvalid>{erros.data}</HintText>}
            </TextField>
            <TarefasDaNota consulta={tarefasEmCurso} selecionadas={selecionadas} aoMudar={setSelecionadas} />
            <Button type="submit" size="md" isLoading={estaSalvando} showTextWhileLoading>
                Salvar nota
            </Button>
        </form>
    );
}
