import { type FormEvent, useId, useRef, useState } from "react";
import { flushSync } from "react-dom";
import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import {
    type EdicaoFase,
    type ErrosEdicao,
    LIMITES_DAS_LISTAS,
    MAXIMO_OBJETIVO_FASE,
    MAXIMO_TITULO_FASE,
    type NomeDaLista,
    montarConteudo,
    validarEdicao,
} from "../edicao";
import type { ConteudoFase, Fase } from "../tipos";
import { ListaEditavel } from "./ListaEditavel";

type PropsFormularioFase = {
    titulo: string;
    fase: Fase;
    inicial: EdicaoFase;
    estaSalvando: boolean;
    mensagemDeErro?: string;
    /** A versão salva em outra aba, para a pessoa comparar. */
    versaoSalva?: Fase;
    aoSalvar: (conteudo: ConteudoFase) => void;
    aoCancelar: () => void;
};

export function FormularioFase({ titulo, fase, inicial, estaSalvando, mensagemDeErro, versaoSalva, aoSalvar, aoCancelar }: PropsFormularioFase) {
    const id = useId();
    const formulario = useRef<HTMLFormElement>(null);
    const [edicao, setEdicao] = useState(inicial);
    const [erros, setErros] = useState<ErrosEdicao>({});

    function mudar(campos: Partial<EdicaoFase>) {
        setEdicao((atual) => ({ ...atual, ...campos }));
    }

    function propsDaLista(lista: NomeDaLista) {
        return {
            itens: edicao[lista],
            limites: LIMITES_DAS_LISTAS[lista],
            aoMudar: (itens: EdicaoFase[NomeDaLista]) => mudar({ [lista]: itens }),
        };
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        const encontrados = validarEdicao(edicao);
        flushSync(() => setErros(encontrados));
        if (Object.keys(encontrados).length === 0) {
            aoSalvar(montarConteudo(fase, edicao));
            return;
        }
        formulario.current?.querySelector<HTMLElement>("[aria-invalid=true], fieldset[aria-describedby] :is(textarea, button)")?.focus();
    }

    return (
        <form ref={formulario} noValidate aria-labelledby={id} onSubmit={aoEnviar} className="flex flex-col gap-5">
            <h2 id={id} className="font-display text-cartao font-bold text-primary">
                {titulo}
            </h2>
            <Input
                autoFocus
                label="Título"
                autoComplete="off"
                maxLength={MAXIMO_TITULO_FASE}
                value={edicao.titulo}
                onChange={(valor) => mudar({ titulo: valor })}
                isInvalid={Boolean(erros.titulo)}
                hint={erros.titulo}
            />
            <CampoTextoLongo
                rotulo="Objetivo"
                maxLength={MAXIMO_OBJETIVO_FASE}
                value={edicao.objetivo}
                onChange={(valor) => mudar({ objetivo: valor })}
                erro={erros.objetivo}
            />
            <Input
                label="Duração em semanas (opcional)"
                inputMode="numeric"
                autoComplete="off"
                className="sm:max-w-70"
                value={edicao.semanas}
                onChange={(valor) => mudar({ semanas: valor })}
                isInvalid={Boolean(erros.semanas)}
                hint={erros.semanas}
            />
            <ListaEditavel titulo="Tarefas" nomeDoItem="tarefa" erro={erros.tarefas} {...propsDaLista("tarefas")} />
            <ListaEditavel titulo="Tópicos" nomeDoItem="tópico" erro={erros.topicos} {...propsDaLista("topicos")} />
            <ListaEditavel titulo="Skills" nomeDoItem="skill" erro={erros.skills} {...propsDaLista("skills")} />
            <ListaEditavel titulo="Soft skills" nomeDoItem="soft skill" {...propsDaLista("softSkills")} />
            {mensagemDeErro && <AvisoErro mensagem={mensagemDeErro} />}
            {versaoSalva && <VersaoSalva fase={versaoSalva} />}
            <div className="flex flex-wrap gap-2.5">
                <Button type="submit" size="md" isLoading={estaSalvando}>
                    {versaoSalva ? "Salvar a minha versão" : "Salvar"}
                </Button>
                <Button color="secondary" size="md" isDisabled={estaSalvando} onClick={aoCancelar}>
                    {versaoSalva ? "Ficar com a versão salva" : "Cancelar"}
                </Button>
            </div>
        </form>
    );
}

type PropsVersaoSalva = {
    fase: Fase;
};

function VersaoSalva({ fase }: PropsVersaoSalva) {
    return (
        <section className="rounded-[22px] bg-primary px-5.5 py-5">
            <h3 className="font-body font-semibold tracking-normal text-primary">Versão salva na outra aba</h3>
            <dl className="mt-2 grid gap-x-4 gap-y-2 sm:grid-cols-[auto_1fr] [&_dt]:text-tertiary">
                <dt>Título</dt>
                <dd>{fase.title}</dd>
                <dt>Objetivo</dt>
                <dd>{fase.objective}</dd>
                <dt>Tarefas</dt>
                <dd>{fase.tasks.map((tarefa) => tarefa.title).join("; ")}</dd>
                <dt>Tópicos</dt>
                <dd>{fase.topics.join("; ")}</dd>
                <dt>Skills</dt>
                <dd>{fase.skills.map((skill) => skill.name).join("; ")}</dd>
            </dl>
        </section>
    );
}
