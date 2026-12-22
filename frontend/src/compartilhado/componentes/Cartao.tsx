import type { ReactNode } from "react";

type PropsCartao = {
    titulo?: string;
    children: ReactNode;
};

export function Cartao({ titulo, children }: PropsCartao) {
    return (
        <section className="flex flex-col gap-2 rounded-[26px] bg-primary px-7 py-6.5">
            {titulo && <h2 className="font-display text-cartao font-bold text-primary">{titulo}</h2>}
            {children}
        </section>
    );
}
