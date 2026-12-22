import { useState } from "react";
import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import { useRemoverConfigIa } from "../hooks/use-remover-config-ia";
import { NOMES_PROVEDORES } from "../provedores";
import type { ConfigIa, Provedor } from "../tipos";
import { LogoProvedor } from "./LogoProvedor";

const TITULOS = {
    valid: "Chave validada e salva",
    unverified: "Chave salva sem verificação",
    invalid: "Chave recusada pelo provedor",
};

type PropsResumoChaveIa = {
    config: ConfigIa;
    aoTrocar: () => void;
};

export function ResumoChaveIa({ config, aoTrocar }: PropsResumoChaveIa) {
    const remover = useRemoverConfigIa();
    const [estaConfirmando, setEstaConfirmando] = useState(false);
    const testadaEm = config.lastTestedAt ? new Date(config.lastTestedAt).toLocaleString("pt-BR") : "Nunca";

    function aoPedirRemocao() {
        setEstaConfirmando(true);
    }

    function aoCancelarRemocao() {
        setEstaConfirmando(false);
    }

    function aoRemover() {
        remover.mutate();
    }

    return (
        <section className="flex flex-col gap-6.5 rounded-[34px] bg-noite px-7 py-8 text-white sm:px-10 sm:py-9">
            <div className="flex flex-col gap-2">
                <p role="status" className="text-md text-texto-noite">
                    {TITULOS[config.status]}
                </p>
                <p className="font-mono text-[28px]/9 font-medium tracking-[-0.02em] break-all sm:text-[40px]/12">{config.maskedKey}</p>
            </div>
            <dl className="flex flex-wrap gap-x-12 gap-y-4">
                <Dado rotulo="Provedor" valor={NOMES_PROVEDORES[config.provider]} logoDe={config.provider} />
                <Dado rotulo="Modelo" valor={descreverModelo(config)} />
                <Dado rotulo="Último teste" valor={testadaEm} />
                {config.baseUrl && <Dado rotulo="URL base" valor={config.baseUrl} />}
            </dl>
            {remover.error && <AvisoErro mensagem={remover.error.message} />}
            {estaConfirmando ? (
                <ConfirmacaoDeRemocao aoRemover={aoRemover} aoCancelar={aoCancelarRemocao} estaRemovendo={remover.isPending} />
            ) : (
                <div className="flex flex-wrap gap-2.5">
                    <Button color="ceu" size="md" onClick={aoTrocar}>
                        Trocar chave
                    </Button>
                    <Button color="noite" size="md" onClick={aoPedirRemocao}>
                        Remover chave
                    </Button>
                </div>
            )}
        </section>
    );
}

function descreverModelo(config: ConfigIa): string {
    if (config.model) {
        return config.model;
    }

    return config.provider === "openai_compatible" ? "Não informado" : "Escolhido pelo app";
}

type PropsConfirmacaoDeRemocao = {
    aoRemover: () => void;
    aoCancelar: () => void;
    estaRemovendo: boolean;
};

function ConfirmacaoDeRemocao({ aoRemover, aoCancelar, estaRemovendo }: PropsConfirmacaoDeRemocao) {
    return (
        <div role="alert" className="flex flex-wrap items-center justify-between gap-3.5 rounded-[22px] bg-primary px-6 py-5 text-md text-primary">
            <p className="flex-1 basis-[300px]">
                <strong className="block font-semibold">Remover esta chave?</strong>
                Ela é apagada na hora, e as funções de IA param até você salvar outra.
            </p>
            <div className="flex gap-2.5">
                <Button color="primary-destructive" size="md" onClick={aoRemover} isLoading={estaRemovendo}>
                    Remover
                </Button>
                <Button color="secondary" size="md" onClick={aoCancelar}>
                    Cancelar
                </Button>
            </div>
        </div>
    );
}

type PropsDado = {
    rotulo: string;
    valor: string;
    logoDe?: Provedor;
};

function Dado({ rotulo, valor, logoDe }: PropsDado) {
    return (
        <div>
            <dt className="text-md text-texto-noite">{rotulo}</dt>
            <dd className="flex items-center gap-2 text-md font-semibold break-all">
                {logoDe && <LogoProvedor provedor={logoDe} className="size-5 shrink-0" />}
                {valor}
            </dd>
        </div>
    );
}
