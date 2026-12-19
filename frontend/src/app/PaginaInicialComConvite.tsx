import { Link } from "react-router";
import { ConviteConfigurarIa } from "@/compartilhado/componentes/ConviteConfigurarIa";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { useConfigIa } from "@/features/chave-ia";
import { PaginaInicial } from "@/features/saude";

export function PaginaInicialComConvite() {
    const consulta = useConfigIa();

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Carregando..." />;
    }

    // Só com a certeza de que não há chave; numa falha de consulta a página segue normal.
    if (consulta.data === null) {
        const link = (
            <Link to="/configuracoes/ia" className="font-semibold text-primary underline decoration-brand-500 underline-offset-4">
                Configurar chave de IA
            </Link>
        );
        return <ConviteConfigurarIa acao={link} />;
    }

    return <PaginaInicial />;
}
