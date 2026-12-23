import { type FormEvent, type KeyboardEvent, useRef, useState } from "react";
import { CampoData } from "@/compartilhado/componentes/CampoData";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { dataLocal, formatarData } from "../datas";
import type { EdicaoDeNota } from "../hooks/use-edicao-de-nota";
import { useExcluirNota } from "../hooks/use-excluir-nota";
import { MAXIMO_CONTEUDO_NOTA } from "../validacao";
import { ConfirmacaoDeExclusao } from "./ConfirmacaoDeExclusao";
import { TarefasDaNota } from "./TarefasDaNota";

type PropsEdicaoDaNota = {
    controle: EdicaoDeNota;
};

export function EdicaoDaNota({ controle }: PropsEdicaoDaNota) {
    const { edicao, erros, tarefasEmCurso, estaSalvando, fechar, mudar, salvar } = controle;
    const formulario = useRef<HTMLFormElement>(null);
    const [estaConfirmando, setEstaConfirmando] = useState(false);
    const [desistiuDeExcluir, setDesistiuDeExcluir] = useState(false);
    const { excluir, estaExcluindo } = useExcluirNota(fechar);

    if (!edicao) {
        return null;
    }
    const { nota, conteudo, data, tarefaIds } = edicao;

    async function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        if (!(await salvar())) {
            formulario.current?.querySelector<HTMLElement>("[aria-invalid=true]")?.focus();
        }
    }

    function aoDesistirDeExcluir() {
        setEstaConfirmando(false);
        setDesistiuDeExcluir(true);
    }

    function aoTeclarNaConfirmacao(evento: KeyboardEvent) {
        if (evento.key === "Escape") {
            evento.preventDefault();
            aoDesistirDeExcluir();
        }
    }

    return (
        <form
            ref={formulario}
            noValidate
            aria-label={`Editar nota de ${formatarData(nota.noteDate)}`}
            data-entrada="bloco"
            onSubmit={aoEnviar}
            className="flex flex-col items-start gap-5 [&_textarea]:min-h-32"
        >
            <CampoTextoLongo
                autoFocus
                rotulo="Sua nota"
                maxLength={MAXIMO_CONTEUDO_NOTA}
                value={conteudo}
                onChange={(valor) => mudar({ conteudo: valor })}
                erro={erros.conteudo}
            />
            <CampoData
                rotulo="Data"
                valor={data}
                aoMudar={(valor) => mudar({ data: valor })}
                maximo={dataLocal(new Date())}
                erro={erros.data}
                className="sm:max-w-60"
            />
            <TarefasDaNota consulta={tarefasEmCurso} daNota={nota.tasks} selecionadas={tarefaIds} aoMudar={(ids) => mudar({ tarefaIds: ids })} />
            {estaConfirmando ? (
                <div onKeyDown={aoTeclarNaConfirmacao} className="w-full">
                    <ConfirmacaoDeExclusao aoExcluir={() => excluir(nota)} aoCancelar={aoDesistirDeExcluir} estaExcluindo={estaExcluindo} />
                </div>
            ) : (
                <div className="flex w-full flex-wrap gap-2.5">
                    <Button type="submit" size="md" isLoading={estaSalvando} showTextWhileLoading>
                        Salvar
                    </Button>
                    <Button color="secondary" size="md" onClick={fechar} isDisabled={estaSalvando}>
                        Cancelar
                    </Button>
                    <Button
                        color="tertiary-destructive"
                        size="md"
                        autoFocus={desistiuDeExcluir}
                        onClick={() => setEstaConfirmando(true)}
                        isDisabled={estaSalvando}
                        className="ml-auto"
                    >
                        Excluir
                    </Button>
                </div>
            )}
        </form>
    );
}
