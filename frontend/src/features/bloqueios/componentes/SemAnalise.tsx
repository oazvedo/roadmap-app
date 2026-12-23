import type { ReactNode } from "react";
import { ConviteConfigurarIa } from "@/compartilhado/componentes/ConviteConfigurarIa";
import { Button } from "@/components/base/buttons/button";
import type { MotivoSemAnalise, ResumoBloqueios } from "../tipos";

const NOTAS_PARA_ANALISAR = 3;

type PropsSemAnalise = {
    motivo: MotivoSemAnalise;
    resumo: ResumoBloqueios;
};

/** O que falta para o progresso poder ser analisado, com a ação que resolve. */
export function SemAnalise({ motivo, resumo }: PropsSemAnalise) {
    if (motivo === "ai_key_required") {
        const acao = (
            <Button size="md" href="/configuracoes/ia">
                Configurar chave
            </Button>
        );
        return <ConviteConfigurarIa acao={acao} />;
    }

    if (motivo === "no_active_roadmap") {
        return (
            <CartaoDoMotivo titulo="Aceite a primeira fase do seu roadmap para analisar">
                <p className="text-md text-tertiary">As suas notas são comparadas com as tarefas e skills da fase atual.</p>
                <Button size="md" href="/roadmap">
                    Ir para o roadmap
                </Button>
            </CartaoDoMotivo>
        );
    }

    return (
        <CartaoDoMotivo titulo="Registre mais notas para analisarmos seu progresso">
            <p className="text-md font-semibold text-primary">
                {resumo.notesInPeriod} de {NOTAS_PARA_ANALISAR} notas
            </p>
            <p className="text-md text-tertiary">
                Com {NOTAS_PARA_ANALISAR} notas nos últimos {resumo.periodDays} dias já dá para ver o que está travando.
            </p>
            <Button size="md" href="/diario">
                Escrever nota
            </Button>
        </CartaoDoMotivo>
    );
}

function CartaoDoMotivo({ titulo, children }: { titulo: string; children: ReactNode }) {
    return (
        <section className="flex flex-col items-start gap-3 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
            <h2 className="font-display text-cartao font-bold text-primary">{titulo}</h2>
            {children}
        </section>
    );
}
