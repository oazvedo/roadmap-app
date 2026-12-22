import { Link, Outlet, useLocation, useNavigate } from "react-router";
import { MarcaCareerRoadmap, useSair } from "@/features/autenticacao";
import { RouteProvider } from "@/providers/router-provider";
import { useMovimento } from "../movimento/movimento-de-tela";
import { MenuPrincipal } from "./MenuPrincipal";

export function LayoutApp() {
    const sair = useSair();
    const navegar = useNavigate();
    const { pathname } = useLocation();
    const movimento = useMovimento();
    const entrando = movimento === "entrada";

    function aoSair() {
        sair.mutate(undefined, { onSettled: aoTerminarDeSair });
    }

    function aoTerminarDeSair() {
        navegar("/entrar", { replace: true });
    }

    return (
        <RouteProvider>
            <div data-movimento={entrando ? movimento : undefined} className="flex min-h-dvh flex-col bg-secondary min-[960px]:flex-row">
                <header className="flex flex-col gap-4 px-5 pt-6 min-[960px]:sticky min-[960px]:top-0 min-[960px]:h-dvh min-[960px]:w-[236px] min-[960px]:shrink-0 min-[960px]:gap-7 min-[960px]:pt-7.5 min-[960px]:pr-2 min-[960px]:pb-6">
                    <Link to="/" className="self-start rounded-full px-3 outline-focus-ring focus-visible:outline-3">
                        <MarcaCareerRoadmap />
                    </Link>
                    <MenuPrincipal aoSair={aoSair} estaSaindo={sair.isPending} />
                </header>
                <main className="min-w-0 flex-1 overflow-x-clip px-5 pt-6 pb-8 min-[960px]:pr-7">
                    <div key={pathname} data-movimento={entrando ? undefined : movimento} className="max-w-[1240px]">
                        <Outlet />
                    </div>
                </main>
            </div>
        </RouteProvider>
    );
}
