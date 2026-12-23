import type { FC } from "react";
import { BookOpen01, Home02, Key01, Route } from "@untitledui/icons";

export type ItemDeMenu = {
    para: string;
    nome: string;
    Icone: FC<{ className?: string; "aria-hidden"?: "true" }>;
    /** Sem isto, o item também fica ativo nas telas abaixo dele. */
    soNoEndereco?: boolean;
};

// Um item só entra quando a tela dele existe (RF-13).
export const ITENS_PRINCIPAIS: ItemDeMenu[] = [
    { para: "/", nome: "Início", Icone: Home02, soNoEndereco: true },
    { para: "/roadmap", nome: "Roadmap", Icone: Route },
    { para: "/diario", nome: "Diário", Icone: BookOpen01 },
];

export const ITENS_DA_CONTA: ItemDeMenu[] = [{ para: "/configuracoes/ia", nome: "Chave de IA", Icone: Key01 }];
