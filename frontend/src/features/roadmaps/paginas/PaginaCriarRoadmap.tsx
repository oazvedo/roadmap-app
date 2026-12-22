import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { Cartao } from "@/compartilhado/componentes/Cartao";
import { ConviteConfigurarIa } from "@/compartilhado/componentes/ConviteConfigurarIa";
import { EstadoCarregando } from "@/compartilhado/componentes/EstadoCarregando";
import { Button } from "@/components/base/buttons/button";
import { useUsuarioAtual } from "@/features/autenticacao";
import { useConfigIa } from "@/features/chave-ia";
import { ConversaRoadmap } from "../componentes/ConversaRoadmap";

const O_QUE_RECEBE = [
    "De 3 a 8 fases, em ordem, com a duração de cada uma.",
    "Tópicos de estudo, tarefas, skills técnicas e soft skills.",
    "Um rascunho para você revisar antes de começar.",
];

export function PaginaCriarRoadmap() {
    const consulta = useConfigIa();
    const usuario = useUsuarioAtual();

    if (consulta.isPending || !usuario.data) {
        return <EstadoCarregando mensagem="Carregando..." />;
    }

    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Criar o roadmap" apoio="Duas perguntas e a IA propõe as fases." />
            {consulta.data === null ? (
                <ConviteConfigurarIa
                    acao={
                        <Button href="/configuracoes/ia" size="md">
                            Configurar chave de IA
                        </Button>
                    }
                />
            ) : (
                <div className="grid items-start gap-5 min-[960px]:grid-cols-[3fr_2fr]">
                    <ConversaRoadmap usuarioId={usuario.data.id} />
                    <Cartao titulo="O que você recebe">
                        <ul className="flex list-disc flex-col gap-3 pl-5 text-md text-primary marker:text-brand-secondary">
                            {O_QUE_RECEBE.map((item) => (
                                <li key={item}>{item}</li>
                            ))}
                        </ul>
                        <p className="text-md text-tertiary">As suas respostas vão para o provedor da sua chave de IA.</p>
                    </Cartao>
                </div>
            )}
        </div>
    );
}
