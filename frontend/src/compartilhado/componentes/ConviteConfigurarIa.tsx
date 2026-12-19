import type { ReactNode } from "react";

type PropsConviteConfigurarIa = {
    acao?: ReactNode;
};

export function ConviteConfigurarIa({ acao }: PropsConviteConfigurarIa) {
    return (
        <section className="flex flex-col items-start gap-3 rounded-2xl border border-secondary bg-primary p-6">
            <span className="font-mono text-sm text-tertiary">// sem chave de IA</span>
            <h2 className="font-display text-display-xs font-semibold text-primary">Configure sua chave de IA para continuar</h2>
            <p className="text-md text-tertiary">As funções de IA usam a sua própria chave de um provedor. Sem ela, ficam indisponíveis.</p>
            {acao}
        </section>
    );
}
