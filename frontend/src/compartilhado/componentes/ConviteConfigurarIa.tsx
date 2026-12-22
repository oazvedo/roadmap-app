import type { ReactNode } from "react";

type PropsConviteConfigurarIa = {
    acao?: ReactNode;
};

export function ConviteConfigurarIa({ acao }: PropsConviteConfigurarIa) {
    return (
        <section className="flex flex-col items-start gap-3 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
            <h2 className="font-display text-cartao font-bold text-primary">Configure sua chave de IA para continuar</h2>
            <p className="text-md text-tertiary">As funções de IA usam a sua própria chave de um provedor. Sem ela, ficam indisponíveis.</p>
            {acao}
        </section>
    );
}
