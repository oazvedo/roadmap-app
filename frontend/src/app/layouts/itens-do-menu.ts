import type { FC } from "react";
import { AlertTriangle, BookOpen01, CheckDone01, Home02, Key01, Route } from "@untitledui/icons";

export type ItemDeMenu = {
    para: string;
    nome: string;
    Icone: FC<{ className?: string; "aria-hidden"?: "true" }>;
    /** Sem isto, o item também fica ativo nas telas abaixo dele. */
    soNoEndereco?: boolean;
    /** No celular o item sai da barra e vai para "Mais" (RF-13). */
    ficaEmMais?: boolean;
    mostraBloqueiosAbertos?: boolean;
};

// Um item só entra quando a tela dele existe (RF-13).
export const ITENS_PRINCIPAIS: ItemDeMenu[] = [
    { para: "/", nome: "Início", Icone: Home02, soNoEndereco: true },
    { para: "/roadmap", nome: "Roadmap", Icone: Route },
    { para: "/diario", nome: "Diário", Icone: BookOpen01 },
    { para: "/skills", nome: "Skills", Icone: CheckDone01 },
    { para: "/bloqueios", nome: "Bloqueios", Icone: AlertTriangle, ficaEmMais: true, mostraBloqueiosAbertos: true },
];

export const ITENS_DA_CONTA: ItemDeMenu[] = [{ para: "/configuracoes/ia", nome: "Chave de IA", Icone: Key01 }];

export const ITENS_DA_BARRA = ITENS_PRINCIPAIS.filter((item) => !item.ficaEmMais);

export const ITENS_DE_MAIS = [...ITENS_PRINCIPAIS.filter((item) => item.ficaEmMais), ...ITENS_DA_CONTA];
