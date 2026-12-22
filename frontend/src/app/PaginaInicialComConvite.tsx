import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { ConviteConfigurarIa } from "@/compartilhado/componentes/ConviteConfigurarIa";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { Button } from "@/components/base/buttons/button";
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
            <Button href="/configuracoes/ia" size="md">
                Configurar chave de IA
            </Button>
        );
        return (
            <div className="flex flex-col gap-5">
                <CabecalhoPagina titulo="Início" />
                <ConviteConfigurarIa acao={link} />
            </div>
        );
    }

    return <PaginaInicial />;
}
