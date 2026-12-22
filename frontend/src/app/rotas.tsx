import { Outlet, type RouteObject } from "react-router";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { PaginaCadastro, PaginaEntrar, PaginaPrivacidade } from "@/features/autenticacao";
import { PaginaChaveIa } from "@/features/chave-ia";
import { PaginaCriarRoadmap, PaginaRoadmap } from "@/features/roadmaps";
import { PaginaInicialComConvite } from "./PaginaInicialComConvite";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { RotaProtegida } from "./RotaProtegida";
import { RotaSomenteVisitante } from "./RotaSomenteVisitante";
import { LayoutApp } from "./layouts/LayoutApp";
import { type DadosTelaPublica, LayoutAutenticacao } from "./layouts/LayoutAutenticacao";

const TELA_ENTRAR: DadosTelaPublica = { tituloDaFaixa: "Do cargo de hoje ao cargo que você quer", jaComecou: true };
const TELA_CADASTRO: DadosTelaPublica = { tituloDaFaixa: "Comece pelo cargo que você quer", jaComecou: false };

const rotasDoApp: RouteObject[] = [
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
                    { path: "/roadmap", element: <PaginaRoadmap /> },
                    { path: "/roadmap/novo", element: <PaginaCriarRoadmap /> },
                    { path: "/roadmap/:id", element: <PaginaRoadmap /> },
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

function AppComToasts() {
    return (
        <>
            <Outlet />
            <RegiaoToasts />
        </>
    );
}

export const rotas: RouteObject[] = [{ element: <AppComToasts />, children: rotasDoApp }];
