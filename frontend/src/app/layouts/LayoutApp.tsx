import type { MouseEvent } from "react";
import { Link, Outlet, useLocation, useNavigate } from "react-router";
import { useConsultaDeMidia } from "@/compartilhado/hooks/use-consulta-de-midia";
import { MarcaCareerRoadmap, useSair, useUsuarioAtual } from "@/features/autenticacao";
import { useBloqueiosAbertos } from "@/features/bloqueios";
import { RouteProvider } from "@/providers/router-provider";
import { cx } from "@/utils/cx";
import { useMovimento } from "../movimento/movimento-de-tela";
import { BarraInferior } from "./BarraInferior";
import { MenuPrincipal } from "./MenuPrincipal";

const ID_DO_CONTEUDO = "conteudo";

export function LayoutApp() {
    const sair = useSair();
    const usuario = useUsuarioAtual();
    // A página não encontrada usa este layout também sem sessão.
    const bloqueiosAbertos = useBloqueiosAbertos(usuario.data !== undefined && usuario.data !== null);
    const navegar = useNavigate();
    const { pathname } = useLocation();
    const movimento = useMovimento();
    const entrando = movimento === "entrada";
    const telaEstreita = useConsultaDeMidia("(max-width: 959px)");
    // Na conversa a barra sai, para dar espaço ao teclado e à resposta (RF-13).
    const mostraBarra = telaEstreita && pathname !== "/roadmap/novo";

    // Sem seguir o link: mudar o endereço faria o roteador tratar como outra navegação.
    function aoPularParaOConteudo(evento: MouseEvent) {
        evento.preventDefault();
        document.getElementById(ID_DO_CONTEUDO)?.focus();
    }

    function aoSair() {
        sair.mutate(undefined, { onSettled: aoTerminarDeSair });
    }

    function aoTerminarDeSair() {
        navegar("/entrar", { replace: true });
    }

    return (
        <RouteProvider>
            <div data-movimento={entrando ? movimento : undefined} className="flex min-h-dvh flex-col bg-secondary min-[960px]:flex-row">
                <a
                    href={`#${ID_DO_CONTEUDO}`}
                    onClick={aoPularParaOConteudo}
                    className="sr-only rounded-full bg-primary font-semibold text-brand-secondary outline-focus-ring focus:not-sr-only focus:absolute focus:top-3 focus:left-3 focus:z-10 focus:px-4 focus:py-2.5 focus:outline-3"
                >
                    Pular para o conteúdo
                </a>
                <header className="flex flex-col gap-4 px-5 pt-6 min-[960px]:sticky min-[960px]:top-0 min-[960px]:h-dvh min-[960px]:w-[236px] min-[960px]:shrink-0 min-[960px]:gap-7 min-[960px]:pt-7.5 min-[960px]:pr-2 min-[960px]:pb-6">
                    <Link to="/" className="self-start rounded-full px-3 outline-focus-ring focus-visible:outline-3">
                        <MarcaCareerRoadmap />
                    </Link>
                    {!telaEstreita && (
                        <MenuPrincipal email={usuario.data?.email} bloqueiosAbertos={bloqueiosAbertos} aoSair={aoSair} estaSaindo={sair.isPending} />
                    )}
                </header>
                <main
                    id={ID_DO_CONTEUDO}
                    tabIndex={-1}
                    className={cx("min-w-0 flex-1 overflow-x-clip px-5 pt-6 pb-8 outline-none min-[960px]:pr-7", mostraBarra && "pb-28")}
                >
                    <div key={pathname} data-movimento={entrando ? undefined : movimento} className="max-w-[1240px]">
                        <Outlet />
                    </div>
                </main>
                {mostraBarra && <BarraInferior email={usuario.data?.email} bloqueiosAbertos={bloqueiosAbertos} aoSair={aoSair} estaSaindo={sair.isPending} />}
            </div>
        </RouteProvider>
    );
}
