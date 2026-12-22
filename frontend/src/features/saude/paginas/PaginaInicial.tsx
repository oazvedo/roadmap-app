import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { BadgeWithDot } from "@/components/base/badges/badges";
import { useSaude } from "../hooks/use-saude";
import type { Saude } from "../tipos";

export function PaginaInicial() {
    return (
        <section className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Status do sistema" />
            <ConteudoSaude />
        </section>
    );
}

function ConteudoSaude() {
    const consulta = useSaude();

    function aoTentarNovamente() {
        void consulta.refetch();
    }

    if (consulta.isPending) {
        return <EstadoCarregando mensagem="Verificando o sistema..." />;
    }

    if (consulta.isError) {
        return <EstadoErro titulo="API indisponível" mensagem={consulta.error.message} aoTentarNovamente={aoTentarNovamente} />;
    }

    return <ListaServicos saude={consulta.data} />;
}

type PropsListaServicos = {
    saude: Saude;
};

function ListaServicos({ saude }: PropsListaServicos) {
    return (
        <ul className="divide-y divide-secondary rounded-[26px] bg-primary px-7 py-3">
            <ItemServico nome="API" estaDisponivel />
            <ItemServico nome="Banco de dados" estaDisponivel={saude.database === "ok"} />
        </ul>
    );
}

type PropsItemServico = {
    nome: string;
    estaDisponivel: boolean;
};

function ItemServico({ nome, estaDisponivel }: PropsItemServico) {
    const cor = estaDisponivel ? "brand" : "error";
    const texto = estaDisponivel ? "Disponível" : "Indisponível";

    return (
        <li className="flex items-center justify-between py-3">
            <span className="text-md text-primary">{nome}</span>
            <BadgeWithDot color={cor}>{texto}</BadgeWithDot>
        </li>
    );
}
