import type { RouteObject } from "react-router";
import { PaginaCadastro, PaginaEntrar, PaginaPrivacidade } from "@/features/autenticacao";
import { PaginaChaveIa } from "@/features/chave-ia";
import { PaginaInicialComConvite } from "./PaginaInicialComConvite";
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

const TELA_CADASTRO: DadosTelaPublica = {
    comentario: COMENTARIO_HERO,
    tituloInicio: "Comece pelo cargo que você",
    tituloDestaque: "quer.",
    apoio: "Crie a conta, conecte a sua chave de IA e receba um roadmap em fases para o seu objetivo.",
    linkCabecalho: { texto: "Entrar", para: "/entrar" },
};

export const rotas: RouteObject[] = [
    {
        element: <LayoutAutenticacao />,
        children: [
            {
                element: <RotaSomenteVisitante />,
                children: [
                    { path: "/entrar", handle: TELA_ENTRAR, element: <PaginaEntrar /> },
                    { path: "/criar-conta", handle: TELA_CADASTRO, element: <PaginaCadastro /> },
                ],
            },
            { path: "/privacidade", element: <PaginaPrivacidade /> },
        ],
    },
    {
        element: <RotaProtegida />,
        children: [
            {
                element: <LayoutApp />,
                children: [
                    { path: "/", element: <PaginaInicialComConvite /> },
                    { path: "/configuracoes/ia", element: <PaginaChaveIa /> },
                ],
            },
        ],
    },
    {
        element: <LayoutApp />,
        children: [{ path: "*", element: <PaginaNaoEncontrada /> }],
    },
];
