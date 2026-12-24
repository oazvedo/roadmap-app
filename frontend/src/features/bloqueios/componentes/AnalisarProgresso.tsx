import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import { ehMotivoSemAnalise, useAnalisarProgresso } from "../hooks/use-analisar-progresso";
import type { MotivoSemAnalise, ResultadoAnalise } from "../tipos";

type PropsAnalisarProgresso = {
    motivo: MotivoSemAnalise | null;
};

export function AnalisarProgresso({ motivo }: PropsAnalisarProgresso) {
    const { analisar, estaAnalisando, erro, resultado } = useAnalisarProgresso();
    // O cartão do motivo já explica o 422; repetir falharia de novo.
    const falha = erro && !(ehMotivoSemAnalise(erro) && motivo) ? erro : null;

    function mensagem() {
        if (estaAnalisando) {
            return "Analisando as suas notas. Isso pode levar um minuto.";
        }
        return resultado ? resumirAnalise(resultado) : "";
    }

    return (
        <div className="flex flex-col items-start gap-3">
            <Button
                size="md"
                className="w-full sm:w-auto motion-reduce:[&_circle]:animate-none"
                isDisabled={motivo !== null}
                isLoading={estaAnalisando}
                showTextWhileLoading
                onClick={analisar}
            >
                Analisar progresso
            </Button>
            <p role="status" className="px-2 text-md text-tertiary empty:hidden">
                {mensagem()}
            </p>
            {falha && (
                <>
                    <AvisoErro mensagem={falha.message} />
                    {!ehMotivoSemAnalise(falha) && (
                        <Button color="secondary" size="md" isDisabled={motivo !== null} onClick={analisar}>
                            Tentar novamente
                        </Button>
                    )}
                </>
            )}
        </div>
    );
}

function resumirAnalise({ opened, updated }: ResultadoAnalise): string {
    const partes = [];
    if (opened > 0) {
        partes.push(opened === 1 ? "1 bloqueio novo" : `${opened} bloqueios novos`);
    }
    if (updated > 0) {
        partes.push(updated === 1 ? "1 atualizado" : `${updated} atualizados`);
    }
    if (partes.length === 0) {
        return "Análise concluída: nada de novo travando.";
    }
    return `Análise concluída: ${partes.join(" e ")}.`;
}
