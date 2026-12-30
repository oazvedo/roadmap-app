import { type ReactNode, Suspense, lazy } from "react";
import { Outlet, type RouteObject, ScrollRestoration } from "react-router";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { PaginaNaoEncontrada } from "./PaginaNaoEncontrada";
import { RotaProtegida } from "./RotaProtegida";
import { RotaSomenteVisitante } from "./RotaSomenteVisitante";
import { LayoutApp } from "./layouts/LayoutApp";
import { type DadosTelaPublica, LayoutAutenticacao } from "./layouts/LayoutAutenticacao";
import { ContextoMovimento, useMovimentoDaNavegacao } from "./movimento/movimento-de-tela";

const TELA_ENTRAR: DadosTelaPublica = { tituloDaFaixa: "Do cargo de hoje ao cargo que você quer", jaComecou: true };
const TELA_CADASTRO: DadosTelaPublica = { tituloDaFaixa: "Comece pelo cargo que você quer", jaComecou: false };

const PaginaCadastro = lazy(() => import("@/features/autenticacao/paginas/PaginaCadastro").then(({ PaginaCadastro }) => ({ default: PaginaCadastro })));
const PaginaEntrar = lazy(() => import("@/features/autenticacao/paginas/PaginaEntrar").then(({ PaginaEntrar }) => ({ default: PaginaEntrar })));
const PaginaPrivacidade = lazy(() =>
    import("@/features/autenticacao/paginas/PaginaPrivacidade").then(({ PaginaPrivacidade }) => ({ default: PaginaPrivacidade })),
);
const PaginaBloqueios = lazy(() => import("@/features/bloqueios/paginas/PaginaBloqueios").then(({ PaginaBloqueios }) => ({ default: PaginaBloqueios })));
const PaginaChaveIa = lazy(() => import("@/features/chave-ia/paginas/PaginaChaveIa").then(({ PaginaChaveIa }) => ({ default: PaginaChaveIa })));
const PaginaDiario = lazy(() => import("@/features/diario/paginas/PaginaDiario").then(({ PaginaDiario }) => ({ default: PaginaDiario })));
const PaginaCriarRoadmap = lazy(() =>
    import("@/features/roadmaps/paginas/PaginaCriarRoadmap").then(({ PaginaCriarRoadmap }) => ({ default: PaginaCriarRoadmap })),
);
const PaginaRoadmap = lazy(() => import("@/features/roadmaps/paginas/PaginaRoadmap").then(({ PaginaRoadmap }) => ({ default: PaginaRoadmap })));
const NotasDaTarefa = lazy(() => import("@/features/diario").then(({ NotasDaTarefa }) => ({ default: NotasDaTarefa })));
const PaginaInicialComConvite = lazy(() => import("./PaginaInicialComConvite").then(({ PaginaInicialComConvite }) => ({ default: PaginaInicialComConvite })));

function comCarregamento(pagina: ReactNode) {
    return <Suspense fallback={<EstadoCarregando mensagem="Carregando a página..." />}>{pagina}</Suspense>;
}

const rotasDoApp: RouteObject[] = [
    {
        element: <LayoutAutenticacao />,
        children: [
            {
                element: <RotaSomenteVisitante />,
                children: [
                    { path: "/entrar", handle: TELA_ENTRAR, element: comCarregamento(<PaginaEntrar />) },
                    { path: "/criar-conta", handle: TELA_CADASTRO, element: comCarregamento(<PaginaCadastro />) },
                ],
            },
            { path: "/privacidade", element: comCarregamento(<PaginaPrivacidade />) },
        ],
    },
    {
        element: <RotaProtegida />,
        children: [
            {
                element: <LayoutApp />,
                children: [
                    { path: "/", element: comCarregamento(<PaginaInicialComConvite />) },
                    { path: "/roadmap", element: comCarregamento(<PaginaRoadmapCarregada />) },
                    { path: "/roadmap/novo", element: comCarregamento(<PaginaCriarRoadmap />) },
                    { path: "/roadmap/:id", element: comCarregamento(<PaginaRoadmapCarregada />) },
                    { path: "/diario", element: comCarregamento(<PaginaDiario />) },
                    { path: "/bloqueios", element: comCarregamento(<PaginaBloqueios />) },
                    { path: "/configuracoes/ia", element: comCarregamento(<PaginaChaveIa />) },
                ],
            },
        ],
    },
    {
        element: <LayoutApp />,
        children: [{ path: "*", element: <PaginaNaoEncontrada /> }],
    },
];

function PaginaRoadmapCarregada() {
    return <PaginaRoadmap detalheDaTarefa={mostrarNotasDaTarefa} />;
}

function mostrarNotasDaTarefa(tarefaId: string) {
    return <NotasDaTarefa tarefaId={tarefaId} />;
}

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
