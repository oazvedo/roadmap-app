import { Navigate, Outlet, useLocation } from "react-router";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { ehNaoAutenticado, useUsuarioAtual } from "@/features/autenticacao";

export function RotaProtegida() {
    const consulta = useUsuarioAtual();
    const localizacao = useLocation();

    function aoTentarNovamente() {
        void consulta.refetch();
    }

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Verificando a sessão..." />;
    }

    if (ehNaoAutenticado(consulta.error)) {
        return <Navigate to="/entrar" replace state={{ origem: localizacao }} />;
    }

    if (consulta.isError) {
        return <EstadoErro titulo="API indisponível" mensagem={consulta.error.message} aoTentarNovamente={aoTentarNovamente} />;
    }

    return <Outlet />;
}
