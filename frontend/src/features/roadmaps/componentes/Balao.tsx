import type { ReactNode } from "react";
import { cx } from "@/utils/cx";

type PropsBalao = {
    autor: "ia" | "pessoa";
    children: ReactNode;
};

export function Balao({ autor, children }: PropsBalao) {
    const ehDaPessoa = autor === "pessoa";

    return (
        <div
            data-entrada={ehDaPessoa ? "fala" : "resposta"}
            className={cx(
                "max-w-[560px] rounded-[22px] px-5 py-3.5 text-md wrap-anywhere",
                ehDaPessoa ? "self-end rounded-br-md bg-brand-solid text-white" : "self-start rounded-bl-md bg-secondary text-primary",
            )}
        >
            <span className="sr-only">{ehDaPessoa ? "Você:" : "IA:"} </span>
            {children}
        </div>
    );
}
