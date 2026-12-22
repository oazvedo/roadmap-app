import type { ReactNode } from "react";
import { ChevronDown } from "@untitledui/icons";

type PropsRecolhivel = {
    titulo: string;
    comecaAberto?: boolean;
    children: ReactNode;
};

export function Recolhivel({ titulo, comecaAberto, children }: PropsRecolhivel) {
    return (
        <details open={comecaAberto} className="group/recolhivel -my-2">
            <summary className="flex min-h-11 w-fit cursor-pointer list-none items-center gap-2 rounded-xl text-md font-semibold text-brand-secondary outline-focus-ring focus-visible:outline-3 [&::-webkit-details-marker]:hidden">
                {titulo}
                <ChevronDown aria-hidden="true" className="size-5 group-open/recolhivel:rotate-180" />
            </summary>
            <div data-entrada="bloco" className="pt-1.5 pb-2">
                {children}
            </div>
        </details>
    );
}
