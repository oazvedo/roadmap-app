import { Link, Outlet, useNavigate } from "react-router";
import { Button } from "@/components/base/buttons/button";
import { useSair } from "@/features/autenticacao";
import { RouteProvider } from "@/providers/router-provider";

export function LayoutApp() {
    const sair = useSair();
    const navegar = useNavigate();

    function aoSair() {
        sair.mutate(undefined, { onSettled: aoTerminarDeSair });
    }

    function aoTerminarDeSair() {
        navegar("/entrar", { replace: true });
    }

    return (
        <RouteProvider>
            <div className="min-h-dvh bg-secondary">
                <header className="flex items-center justify-between border-b border-secondary bg-primary px-4 py-4">
                    <Link to="/" className="font-display text-lg font-semibold text-primary">
                        Career Roadmap AI
                    </Link>
                    <Button color="secondary" size="sm" onClick={aoSair} isLoading={sair.isPending}>
                        Sair
                    </Button>
                </header>
                <main className="mx-auto max-w-3xl px-4 py-8">
                    <Outlet />
                </main>
            </div>
        </RouteProvider>
    );
}
