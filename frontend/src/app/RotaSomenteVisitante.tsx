import { Navigate, Outlet } from "react-router";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { useUsuarioAtual } from "@/features/autenticacao";

export function RotaSomenteVisitante() {
    const consulta = useUsuarioAtual();

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Verificando a sessão..." />;
    }

    if (consulta.isSuccess) {
        return <Navigate to="/" replace />;
    }

    return <Outlet />;
}
