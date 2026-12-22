import { useState } from "react";
import { flushSync } from "react-dom";
import { Button } from "@/components/base/buttons/button";
import { podeSerEditada } from "../andamento";
import type { MudancaDeFase } from "../hooks/use-mudar-trilha";
import type { Fase, Roadmap, StatusTarefa } from "../tipos";
import { AcoesDaFase, type EstadoDaAcao } from "./AcoesDaFase";
import { EdicaoDaFase } from "./EdicaoDaFase";
import { FaseDaTrilha, focarFase } from "./FaseDaTrilha";

type PropsItemDaTrilha = {
    roadmap: Roadmap;
    fase: Fase;
    anterior?: Fase;
    proxima?: Fase;
    estado: EstadoDaAcao;
    aoMudarFase: (mudanca: MudancaDeFase) => void;
    aoMudarTarefa: (tarefaId: string, status: StatusTarefa) => void;
    aoCancelar: (faseId: string) => void;
};

/** Uma fase com as suas ações. Cada uma guarda a própria edição, e abrir outra não perde o que foi digitado. */
export function ItemDaTrilha({ roadmap, fase, anterior, proxima, estado, aoMudarFase, aoMudarTarefa, aoCancelar }: PropsItemDaTrilha) {
    const [estaEditando, setEstaEditando] = useState(false);

    function fecharEdicao() {
        // O título só volta à tela, e só então pode receber o foco, depois deste desenho.
        flushSync(() => setEstaEditando(false));
        focarFase(fase.id);
    }

    if (roadmap.status === "archived") {
        return <FaseDaTrilha fase={fase} proxima={proxima} />;
    }
    return (
        <FaseDaTrilha
            fase={fase}
            proxima={proxima}
            aoMudarTarefa={aoMudarTarefa}
            formulario={estaEditando && <EdicaoDaFase roadmapId={roadmap.id} fase={fase} aoFechar={fecharEdicao} />}
        >
            <div className="flex flex-wrap items-center gap-2.5 empty:hidden">
                <AcoesDaFase
                    fase={fase}
                    anterior={anterior}
                    estado={estado}
                    aoAceitar={(arquivarAtivo) => aoMudarFase({ tipo: "aceitar", faseId: fase.id, arquivarAtivo })}
                    aoCancelar={() => aoCancelar(fase.id)}
                    aoConcluir={() => aoMudarFase({ tipo: "concluir", faseId: fase.id })}
                />
                {podeSerEditada(fase) && estado !== "confirmando" && (
                    <Button color="secondary" size="md" isDisabled={estado === "enviando"} onClick={() => setEstaEditando(true)}>
                        Editar fase {fase.order}
                    </Button>
                )}
            </div>
        </FaseDaTrilha>
    );
}
