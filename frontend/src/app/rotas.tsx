import type { RouteObject } from "react-router";
import { PaginaEntrar } from "@/features/autenticacao";
import { PaginaInicial } from "@/features/saude";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { RotaProtegida } from "./RotaProtegida";
import { RotaSomenteVisitante } from "./RotaSomenteVisitante";
import { LayoutApp } from "./layouts/LayoutApp";
import { type DadosTelaPublica, LayoutAutenticacao } from "./layouts/LayoutAutenticacao";

const COMENTARIO_HERO = "// progressão de carreira para devs";

const TELA_ENTRAR: DadosTelaPublica = {
    comentario: COMENTARIO_HERO,
    tituloInicio: "Do cargo atual ao cargo que você",
    tituloDestaque: "quer.",
    apoio: "Roadmap em fases, notas diárias e entrevistas simuladas, rodando com a sua própria chave de IA.",
    linkCabecalho: { texto: "Criar conta", para: "/criar-conta" },
};

export const rotas: RouteObject[] = [
    {
        element: <LayoutAutenticacao />,
        children: [
            {
                element: <RotaSomenteVisitante />,
                children: [{ path: "/entrar", handle: TELA_ENTRAR, element: <PaginaEntrar /> }],
            },
        ],
    },
    {
        element: <RotaProtegida />,
        children: [
            {
                element: <LayoutApp />,
                children: [{ path: "/", element: <PaginaInicial /> }],
            },
        ],
    },
    {
        element: <LayoutApp />,
        children: [{ path: "*", element: <PaginaNaoEncontrada /> }],
    },
];
