import { useState } from "react";
import { flushSync } from "react-dom";
import { Button } from "@/components/base/buttons/button";
import { foiAceita, podeSerEditada } from "../andamento";
import type { MudancaDeFase } from "../hooks/use-mudar-trilha";
import type { Fase, Roadmap, StatusTarefa } from "../tipos";
import { AcoesDaFase, type EstadoDaAcao } from "./AcoesDaFase";
import { EdicaoDaFase, type ModoDeEdicao } from "./EdicaoDaFase";
import { FaseDaTrilha, focarFase } from "./FaseDaTrilha";
import { MoverFase } from "./MoverFase";
import { PedidoDeOutraVersao } from "./PedidoDeOutraVersao";

type ModoDaFase = ModoDeEdicao | "pedir";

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
    const [modo, setModo] = useState<ModoDaFase>();

    function fecharPedido(devolveFoco: boolean) {
        if (devolveFoco) {
            fecharEdicao();
        } else {
            setModo(undefined);
        }
    }

    function montarFormulario() {
        if (modo === "pedir") {
            return <PedidoDeOutraVersao roadmapId={roadmap.id} fase={fase} aoFechar={fecharPedido} />;
        }
        return modo && <EdicaoDaFase modo={modo} roadmapId={roadmap.id} fase={fase} aoFechar={fecharEdicao} />;
    }

    function fecharEdicao() {
        // O título só volta à tela, e só então pode receber o foco, depois deste desenho.
        flushSync(() => setModo(undefined));
        focarFase(fase.id);
    }

    if (roadmap.status === "archived") {
        return <FaseDaTrilha fase={fase} proxima={proxima} />;
    }
    return (
        <FaseDaTrilha fase={fase} proxima={proxima} aoMudarTarefa={aoMudarTarefa} formulario={montarFormulario()}>
            <div className="flex flex-wrap items-center gap-2.5 empty:hidden">
                <AcoesDaFase
                    fase={fase}
                    anterior={anterior}
                    estado={estado}
                    aoAceitar={(arquivarAtivo) => aoMudarFase({ tipo: "aceitar", faseId: fase.id, arquivarAtivo })}
                    aoCancelar={() => aoCancelar(fase.id)}
                    aoConcluir={() => aoMudarFase({ tipo: "concluir", faseId: fase.id })}
                    aoRejeitar={() => aoMudarFase({ tipo: "rejeitar", faseId: fase.id })}
                />
                {fase.status === "rejected" && <AcoesDaRejeitada ordem={fase.order} aoEscolher={setModo} />}
                {podeSerEditada(fase) && estado !== "confirmando" && (
                    <Button color="secondary" size="md" isDisabled={estado === "enviando"} onClick={() => setModo("editar")}>
                        Editar fase {fase.order}
                    </Button>
                )}
                {fase.status === "proposed" && estado !== "confirmando" && (
                    <Button color="secondary" size="md" isDisabled={estado === "enviando"} onClick={() => setModo("pedir")}>
                        Pedir outra versão da fase {fase.order}
                    </Button>
                )}
                {!foiAceita(fase) && estado !== "confirmando" && (
                    <MoverFase
                        fases={roadmap.phases}
                        fase={fase}
                        estaEnviando={estado === "enviando"}
                        aoMover={(novaOrdem) => aoMudarFase({ tipo: "mover", faseId: fase.id, novaOrdem })}
                    />
                )}
            </div>
        </FaseDaTrilha>
    );
}

type PropsAcoesDaRejeitada = {
    ordem: number;
    aoEscolher: (modo: ModoDaFase) => void;
};

function AcoesDaRejeitada({ ordem, aoEscolher }: PropsAcoesDaRejeitada) {
    return (
        <>
            <p className="w-full text-tertiary">Você rejeitou esta fase. Coloque outra no lugar para continuar a trilha.</p>
            <Button size="md" onClick={() => aoEscolher("pedir")}>
                Pedir outra versão da fase {ordem}
            </Button>
            <Button color="secondary" size="md" onClick={() => aoEscolher("escrever")}>
                Escrever fase {ordem} do zero
            </Button>
            <Button color="secondary" size="md" onClick={() => aoEscolher("aproveitar")}>
                Aproveitar a rejeitada
            </Button>
        </>
    );
}
