import { Outlet, type RouteObject, ScrollRestoration } from "react-router";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { PaginaCadastro, PaginaEntrar, PaginaPrivacidade } from "@/features/autenticacao";
import { PaginaBloqueios } from "@/features/bloqueios";
import { PaginaChaveIa } from "@/features/chave-ia";
import { NotasDaTarefa, PaginaDiario } from "@/features/diario";
import { PaginaCriarRoadmap, PaginaRoadmap } from "@/features/roadmaps";
import { PaginaSkills } from "@/features/skills";
import { PaginaInicialComConvite } from "./PaginaInicialComConvite";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { RotaProtegida } from "./RotaProtegida";
import { RotaSomenteVisitante } from "./RotaSomenteVisitante";
import { LayoutApp } from "./layouts/LayoutApp";
import { type DadosTelaPublica, LayoutAutenticacao } from "./layouts/LayoutAutenticacao";
import { ContextoMovimento, useMovimentoDaNavegacao } from "./movimento/movimento-de-tela";

const TELA_ENTRAR: DadosTelaPublica = { tituloDaFaixa: "Do cargo de hoje ao cargo que você quer", jaComecou: true };
const TELA_CADASTRO: DadosTelaPublica = { tituloDaFaixa: "Comece pelo cargo que você quer", jaComecou: false };

function mostrarNotasDaTarefa(tarefaId: string) {
    return <NotasDaTarefa tarefaId={tarefaId} />;
}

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
                    { path: "/roadmap", element: <PaginaRoadmap detalheDaTarefa={mostrarNotasDaTarefa} /> },
                    { path: "/roadmap/novo", element: <PaginaCriarRoadmap /> },
                    { path: "/roadmap/:id", element: <PaginaRoadmap detalheDaTarefa={mostrarNotasDaTarefa} /> },
                    { path: "/diario", element: <PaginaDiario /> },
                    { path: "/skills", element: <PaginaSkills /> },
                    { path: "/bloqueios", element: <PaginaBloqueios /> },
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
    const movimento = useMovimentoDaNavegacao();

    return (
        <ContextoMovimento value={movimento}>
            <Outlet />
            <RegiaoToasts />
            <ScrollRestoration />
        </ContextoMovimento>
    );
}

export const rotas: RouteObject[] = [{ element: <AppComToasts />, children: rotasDoApp }];
