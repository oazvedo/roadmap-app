import { useState } from "react";
import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { EstadoErro } from "@/compartilhado/componentes/EstadoErro";
import { AnalisarProgresso } from "../componentes/AnalisarProgresso";
import { FiltroDeBloqueios } from "../componentes/FiltroDeBloqueios";
import { ListaBloqueios } from "../componentes/ListaBloqueios";
import { ResumoDosBloqueios } from "../componentes/ResumoDosBloqueios";
import { SemAnalise } from "../componentes/SemAnalise";
import { useResumoBloqueios } from "../hooks/use-resumo-bloqueios";
import type { StatusBloqueio } from "../tipos";

const VAZIOS: Record<StatusBloqueio, { titulo: string; texto: string }> = {
    open: { titulo: "Nenhum bloqueio aberto", texto: "O que estiver travando o seu avanço aparece aqui, com as notas que mostram isso." },
    resolved: { titulo: "Nenhum bloqueio resolvido", texto: "O que você marcar como resolvido fica guardado aqui." },
};

export function PaginaBloqueios() {
    const [status, setStatus] = useState<StatusBloqueio>("open");
    const [numeroDaPagina, setNumeroDaPagina] = useState(1);

    const { data: resumo, isPending, error, refetch } = useResumoBloqueios();
    const motivo = resumo?.unavailableReason;
    // Sem poder analisar, o cartão do motivo já é o estado vazio dos abertos.
    const semVazio = status === "open" && motivo;

    function topo() {
        if (isPending) {
            return <EstadoCarregando mensagem="Carregando o resumo..." />;
        }
        if (!resumo) {
            return <EstadoErro titulo="Não foi possível carregar o resumo" mensagem={error?.message ?? ""} aoTentarNovamente={() => refetch()} />;
        }
        return (
            <>
                <ResumoDosBloqueios resumo={resumo} />
                <AnalisarProgresso motivo={resumo.unavailableReason} />
                {motivo && <SemAnalise motivo={motivo} resumo={resumo} />}
            </>
        );
    }

    function aoMudarStatus(novo: StatusBloqueio) {
        setStatus(novo);
        setNumeroDaPagina(1);
    }

    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Bloqueios" apoio="O que está travando o seu avanço, a partir das suas notas." />
            {topo()}
            <FiltroDeBloqueios status={status} aoMudar={aoMudarStatus} />
            <ListaBloqueios
                status={status}
                numeroDaPagina={numeroDaPagina}
                aoMudarPagina={setNumeroDaPagina}
                tarefasDaFase={resumo?.currentPhaseTasks}
                vazio={!semVazio && <SemBloqueios {...VAZIOS[status]} />}
            />
        </div>
    );
}

function SemBloqueios({ titulo, texto }: { titulo: string; texto: string }) {
    return (
        <section className="flex flex-col gap-3 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
            <h2 className="font-display text-cartao font-bold text-primary">{titulo}</h2>
            <p className="text-md text-tertiary">{texto}</p>
        </section>
    );
}
