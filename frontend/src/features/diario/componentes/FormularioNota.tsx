import { type FormEvent, useRef } from "react";
import { CampoData } from "@/compartilhado/componentes/CampoData";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { dataLocal } from "../datas";
import type { NovaNota } from "../hooks/use-nova-nota";
import { MAXIMO_CONTEUDO_NOTA } from "../validacao";
import { TarefasDaNota } from "./TarefasDaNota";

type PropsFormularioNota = {
    controle: NovaNota;
};

export function FormularioNota({ controle }: PropsFormularioNota) {
    const formulario = useRef<HTMLFormElement>(null);
    const { conteudo, data, selecionadas, erros, tarefasEmCurso, estaSalvando } = controle;

    async function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        if (estaSalvando) {
            return;
        }
        if (!(await controle.salvar())) {
            formulario.current?.querySelector<HTMLElement>("[aria-invalid=true]")?.focus();
        }
    }

    return (
        <form
            ref={formulario}
            noValidate
            aria-label="Nova nota"
            onSubmit={aoEnviar}
            className="flex flex-col items-start gap-5 rounded-[26px] bg-primary px-7 py-6.5 [&_textarea]:min-h-40"
        >
            <CampoTextoLongo rotulo="Sua nota" maxLength={MAXIMO_CONTEUDO_NOTA} value={conteudo} onChange={controle.mudarConteudo} erro={erros.conteudo} />
            <CampoData rotulo="Data" valor={data} aoMudar={controle.mudarData} maximo={dataLocal(new Date())} erro={erros.data} className="sm:max-w-60" />
            <TarefasDaNota consulta={tarefasEmCurso} selecionadas={selecionadas} aoMudar={controle.mudarTarefas} />
            <Button type="submit" size="md" isLoading={estaSalvando} showTextWhileLoading>
                Salvar nota
            </Button>
        </form>
    );
}
