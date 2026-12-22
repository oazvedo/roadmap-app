import { useEffect, useRef } from "react";
import { Button } from "@/components/base/buttons/button";
import { FormularioChaveIa } from "@/features/chave-ia";
import { Balao } from "./Balao";

type PropsPedidoDaChave = {
    aoConectar: () => void;
    aoMudarRespostas: () => void;
};

export function PedidoDaChave({ aoConectar, aoMudarRespostas }: PropsPedidoDaChave) {
    return (
        <Balao autor="ia">
            Já tenho o que preciso. Para montar as fases, falta a sua chave de IA.
            <div className="mt-3.5 flex flex-wrap gap-2.5">
                <Button size="md" autoFocus onClick={aoConectar}>
                    Conectar a chave de IA
                </Button>
                <Button color="secondary" size="md" onClick={aoMudarRespostas}>
                    Mudar as respostas
                </Button>
            </div>
        </Balao>
    );
}

type PropsChaveSalva = {
    aoMontar: () => void;
};

export function ChaveSalva({ aoMontar }: PropsChaveSalva) {
    return (
        <Balao autor="ia">
            Chave salva. As suas respostas continuam aqui.
            <div className="mt-3.5">
                <Button size="md" autoFocus onClick={aoMontar}>
                    Montar o roadmap
                </Button>
            </div>
        </Balao>
    );
}

type PropsConectarChave = {
    aoSalvar: () => void;
    aoVoltar: () => void;
};

export function ConectarChave({ aoSalvar, aoVoltar }: PropsConectarChave) {
    const titulo = useRef<HTMLHeadingElement>(null);

    useEffect(() => titulo.current?.focus(), []);

    return (
        <section aria-label="Chave de IA" data-entrada="bloco" className="flex flex-col gap-3.5">
            <div>
                <h2 ref={titulo} tabIndex={-1} className="font-display text-cartao font-bold text-primary outline-none">
                    Conecte a sua chave de IA
                </h2>
                <p className="text-md text-tertiary">
                    É o último passo antes de montar o roadmap, e as suas respostas estão guardadas. O custo fica na sua conta do provedor.
                </p>
            </div>
            <FormularioChaveIa aoSalvar={aoSalvar} aoCancelar={aoVoltar} textoCancelar="Voltar" />
        </section>
    );
}
