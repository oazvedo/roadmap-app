import { Button } from "@/components/base/buttons/button";
import { contarObrigatoriasAbertas, estaEmCurso, foiAceita } from "../andamento";
import type { Fase } from "../tipos";
import { ConfirmarArquivamento } from "./ConfirmarArquivamento";

export type EstadoDaAcao = "parada" | "enviando" | "confirmando";

type PropsAcoesDaFase = {
    fase: Fase;
    anterior?: Fase;
    estado: EstadoDaAcao;
    aoAceitar: (arquivarAtivo: boolean) => void;
    aoCancelar: () => void;
    aoConcluir: () => void;
    aoRejeitar: () => void;
};

export function AcoesDaFase({ fase, anterior, estado, aoAceitar, aoCancelar, aoConcluir, aoRejeitar }: PropsAcoesDaFase) {
    const estaEnviando = estado === "enviando";

    if (estado === "confirmando") {
        return <ConfirmarArquivamento aoConfirmar={() => aoAceitar(true)} aoCancelar={aoCancelar} />;
    }
    if (fase.status === "proposed" && anterior && !foiAceita(anterior)) {
        return <p className="w-full text-tertiary">Para aceitar esta fase, aceite antes a fase {anterior.order}.</p>;
    }
    if (fase.status === "proposed") {
        return (
            <>
                <Button size="md" isLoading={estaEnviando} onClick={() => aoAceitar(false)}>
                    Aceitar fase {fase.order}
                </Button>
                <Button color="secondary" size="md" isDisabled={estaEnviando} onClick={aoRejeitar}>
                    Rejeitar fase {fase.order}
                </Button>
            </>
        );
    }
    if (!estaEmCurso(fase)) {
        return null;
    }

    const abertas = contarObrigatoriasAbertas(fase.tasks);
    if (abertas > 0) {
        return <p className="w-full text-tertiary">{explicarOQueFalta(abertas)}</p>;
    }
    return (
        <Button size="md" isLoading={estaEnviando} onClick={aoConcluir}>
            Concluir fase {fase.order}
        </Button>
    );
}

function explicarOQueFalta(abertas: number): string {
    if (abertas === 1) {
        return "Para concluir a fase, falta 1 tarefa obrigatória.";
    }
    return `Para concluir a fase, faltam ${abertas} tarefas obrigatórias.`;
}
