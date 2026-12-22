import { useEffect, useState } from "react";
import { Check } from "@untitledui/icons";
import { Button } from "@/components/base/buttons/button";
import { cx } from "@/utils/cx";

const ETAPAS = [
    "Pesquisando o que o cargo exige",
    "Mapeando tópicos de estudo",
    "Levantando skills técnicas",
    "Levantando soft skills",
    "Organizando em fases",
];
// A API só responde no fim: as etapas são uma estimativa, com base na mediana de 30 s do EVAL-01.
const DURACAO_DA_ETAPA_MS = 7_000;
const PORCENTAGEM_POR_ETAPA = 100 / ETAPAS.length;

type PropsProgressoGeracao = {
    aoCancelar: () => void;
};

export function ProgressoGeracao({ aoCancelar }: PropsProgressoGeracao) {
    const [etapaAtual, setEtapaAtual] = useState(0);

    useEffect(() => {
        const relogio = setInterval(() => setEtapaAtual(avancar), DURACAO_DA_ETAPA_MS);
        return () => clearInterval(relogio);
    }, []);

    return (
        <div className="flex flex-col items-start gap-3.5 rounded-[22px] bg-secondary px-5.5 py-5 text-md text-primary">
            <p className="flex w-full justify-between gap-3">
                <strong className="font-semibold">Montando o seu roadmap</strong>
                <span>{etapaAtual * PORCENTAGEM_POR_ETAPA}%</span>
            </p>
            <p role="status" className="sr-only">
                {ETAPAS[etapaAtual]}
            </p>
            <ol className="flex flex-col gap-2.5">
                {ETAPAS.map((etapa, indice) => (
                    <li key={etapa} aria-current={indice === etapaAtual ? "step" : undefined} className="flex items-center gap-3">
                        <Marcador concluida={indice < etapaAtual} atual={indice === etapaAtual} />
                        {etapa}
                    </li>
                ))}
            </ol>
            <p className="text-tertiary">Costuma levar cerca de 30 segundos, mas pode passar de um minuto.</p>
            <Button color="secondary" size="md" onClick={aoCancelar}>
                Cancelar
            </Button>
        </div>
    );
}

type PropsMarcador = {
    concluida: boolean;
    atual: boolean;
};

function Marcador({ concluida, atual }: PropsMarcador) {
    return (
        <span
            aria-hidden="true"
            className={cx(
                "flex size-5.5 shrink-0 items-center justify-center rounded-full border-2 border-dotted border-primary",
                concluida && "border-solid border-brand-solid bg-brand-solid",
                atual && "border-5 border-solid border-brand-solid bg-ceu",
            )}
        >
            {concluida && <Check className="size-3.5 stroke-3 text-white" />}
        </span>
    );
}

function avancar(etapa: number): number {
    return Math.min(etapa + 1, ETAPAS.length - 1);
}
