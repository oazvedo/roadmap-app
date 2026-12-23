import { type FormEvent, useState } from "react";
import { CampoData } from "@/compartilhado/componentes/CampoData";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import type { Detalhes } from "../tipos";
import { type ErrosDetalhes, primeiroPrazo, validarDetalhes } from "../validacao";

type PropsFormularioDetalhes = {
    detalhes: Detalhes;
    aoMudar: (detalhes: Detalhes) => void;
    aoCriar: () => void;
    aoPular: () => void;
};

export function FormularioDetalhes({ detalhes, aoMudar, aoCriar, aoPular }: PropsFormularioDetalhes) {
    const [erros, setErros] = useState<ErrosDetalhes>({});

    function propsDoCampo(campo: keyof Detalhes) {
        return {
            name: campo,
            autoComplete: "off",
            value: detalhes[campo],
            onChange: (valor: string) => aoMudar({ ...detalhes, [campo]: valor }),
            isInvalid: Boolean(erros[campo]),
            hint: erros[campo],
        };
    }

    function aoMudarPrazo(prazo: string) {
        aoMudar({ ...detalhes, prazo });
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        const encontrados = validarDetalhes(detalhes, new Date());
        setErros(encontrados);
        if (Object.keys(encontrados).length === 0) {
            aoCriar();
        }
    }

    return (
        <form noValidate onSubmit={aoEnviar} className="flex flex-col gap-4.5 rounded-[22px] bg-secondary px-5.5 py-5">
            <div className="grid gap-4 sm:grid-cols-2">
                <Input autoFocus label="Anos de experiência" inputMode="numeric" placeholder="4" {...propsDoCampo("anos")} />
                <Input label="Horas por semana" inputMode="numeric" placeholder="6" {...propsDoCampo("horas")} />
                <CampoData rotulo="Prazo" valor={detalhes.prazo} aoMudar={aoMudarPrazo} minimo={primeiroPrazo(new Date())} erro={erros.prazo} podeLimpar />
            </div>
            <Input label="Stack" placeholder="Java, Spring, PostgreSQL" {...propsDoCampo("stack")} />
            <Input label="Objetivos e observações" placeholder="Quero conduzir decisões técnicas do time" {...propsDoCampo("objetivos")} />
            <div className="flex flex-wrap gap-2.5">
                <Button type="submit" size="md">
                    Criar o roadmap
                </Button>
                <Button color="tertiary" size="md" onClick={aoPular}>
                    Pular
                </Button>
            </div>
            <p className="text-md text-tertiary">Tudo aqui é opcional.</p>
        </form>
    );
}
