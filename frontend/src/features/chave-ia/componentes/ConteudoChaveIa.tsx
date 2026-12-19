import { useState } from "react";
import { ConviteConfigurarIa } from "@/compartilhado/componentes/ConviteConfigurarIa";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { useConfigIa } from "../hooks/use-config-ia";
import { FormularioChaveIa } from "./FormularioChaveIa";
import { ResumoChaveIa } from "./ResumoChaveIa";

export function ConteudoChaveIa() {
    const consulta = useConfigIa();
    const [estaTrocando, setEstaTrocando] = useState(false);

    function aoTentarNovamente() {
        void consulta.refetch();
    }

    function aoTrocar() {
        setEstaTrocando(true);
    }

    function aoFecharFormulario() {
        setEstaTrocando(false);
    }

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Carregando a chave de IA..." />;
    }

    if (consulta.isError) {
        return <EstadoErro titulo="Não foi possível carregar" mensagem={consulta.error.message} aoTentarNovamente={aoTentarNovamente} />;
    }

    if (!consulta.data) {
        return (
            <>
                <ConviteConfigurarIa />
                <FormularioChaveIa aoSalvar={aoFecharFormulario} />
            </>
        );
    }

    if (estaTrocando) {
        return <FormularioChaveIa atual={consulta.data} aoSalvar={aoFecharFormulario} aoCancelar={aoFecharFormulario} />;
    }

    return <ResumoChaveIa config={consulta.data} aoTrocar={aoTrocar} />;
}
