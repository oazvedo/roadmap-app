import { useEffect } from "react";
import { useMovimentoReduzido } from "@/compartilhado/movimento/use-movimento-reduzido";
import { Button } from "@/components/base/buttons/button";
import { useRolarAte } from "../hooks/use-rolar-ate";
import { useTempoDecorrido } from "../hooks/use-tempo-decorrido";
import { ETAPAS, calcularProgresso } from "../progresso";
import { AnelPorcentagem } from "./AnelPorcentagem";
import { MarcadorEtapa, type SituacaoEtapa } from "./MarcadorEtapa";

const PAUSA_NOS_100_MS = 400;

type PropsProgressoGeracao = {
    pronto: boolean;
    aoTerminar: () => void;
    aoCancelar: () => void;
};

export function ProgressoGeracao({ pronto, aoTerminar, aoCancelar }: PropsProgressoGeracao) {
    const movimentoReduzido = useMovimentoReduzido();
    const decorrido = useTempoDecorrido(pronto);
    const progresso = calcularProgresso(decorrido, { pronto, movimentoReduzido });
    const cartao = useRolarAte<HTMLDivElement>();

    useEffect(() => {
        if (!pronto) {
            return;
        }
        const espera = setTimeout(aoTerminar, PAUSA_NOS_100_MS);
        return () => clearTimeout(espera);
    }, [pronto, aoTerminar]);

    return (
        <div
            ref={cartao}
            data-entrada="resposta"
            className="flex scroll-mb-4 flex-col items-start gap-3.5 rounded-[22px] bg-secondary px-5.5 py-5 text-md text-primary"
        >
            <div className="flex w-full items-center justify-between gap-4">
                <strong className="font-semibold">Montando o seu roadmap</strong>
                <AnelPorcentagem porcentagem={progresso.porcentagem} />
            </div>
            <p role="status" className="sr-only">
                {ETAPAS[Math.min(progresso.concluidas, ETAPAS.length - 1)]}
            </p>
            <ol className="flex flex-col gap-2.5">
                {ETAPAS.map((etapa, indice) => {
                    const situacao = situacaoDa(indice, progresso.concluidas);
                    return (
                        <li key={etapa} aria-current={situacao === "atual" ? "step" : undefined} className="flex items-center gap-3">
                            <MarcadorEtapa situacao={situacao} parte={progresso.parteDaAtual} girando={progresso.esperandoResposta} />
                            <span className={situacao === "falta" ? "text-tertiary" : undefined}>{etapa}</span>
                        </li>
                    );
                })}
            </ol>
            <p className="text-tertiary tabular-nums">{Math.floor(decorrido / 1000)} s. Costuma levar cerca de 30 segundos, mas pode passar de um minuto.</p>
            <Button color="secondary" size="md" onClick={aoCancelar} isDisabled={pronto}>
                Cancelar
            </Button>
        </div>
    );
}

function situacaoDa(indice: number, concluidas: number): SituacaoEtapa {
    if (indice < concluidas) {
        return "feita";
    }
    return indice === concluidas ? "atual" : "falta";
}
