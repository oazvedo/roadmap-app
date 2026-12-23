import { useEffect, useState } from "react";
import { Dialog, Heading, Modal, ModalOverlay } from "react-aria-components";
import { type BlockerFunction, useBlocker } from "react-router";
import { Button } from "@/components/base/buttons/button";

export type Rascunho = {
    temMudancas: boolean;
    estaSalvando: boolean;
    salvar: () => Promise<boolean>;
};

type PropsAvisoNotaNaoSalva = {
    rascunhos: Rascunho[];
};

export function AvisoNotaNaoSalva({ rascunhos }: PropsAvisoNotaNaoSalva) {
    const temMudancas = rascunhos.some((rascunho) => rascunho.temMudancas);
    const estaSalvando = rascunhos.some((rascunho) => rascunho.estaSalvando);
    const bloqueio = useBlocker(deveSegurar);
    const [estaSalvandoParaSair, setEstaSalvandoParaSair] = useState(false);
    const estaOcupado = estaSalvando || estaSalvandoParaSair;
    useAvisoDoNavegador(temMudancas);

    // Para a tela de entrar não se segura: a sessão já acabou e não há como salvar.
    function deveSegurar({ currentLocation, nextLocation }: Parameters<BlockerFunction>[0]): boolean {
        return temMudancas && currentLocation.pathname !== nextLocation.pathname && nextLocation.pathname !== "/entrar";
    }

    function aoContinuar() {
        bloqueio.reset?.();
    }

    function aoSairSemSalvar() {
        bloqueio.proceed?.();
    }

    async function aoSalvarESair() {
        setEstaSalvandoParaSair(true);
        let salvouTudo = true;
        for (const rascunho of rascunhos) {
            if (rascunho.temMudancas && !(await rascunho.salvar())) {
                salvouTudo = false;
            }
        }
        setEstaSalvandoParaSair(false);
        if (salvouTudo) {
            bloqueio.proceed?.();
        } else {
            bloqueio.reset?.();
        }
    }

    return (
        <ModalOverlay
            isOpen={bloqueio.state === "blocked"}
            onOpenChange={aoContinuar}
            isKeyboardDismissDisabled={estaOcupado}
            className="janela-veu fixed inset-0 z-50 flex items-center justify-center bg-noite/50 p-5"
        >
            <Modal className="janela max-h-full w-full max-w-md overflow-y-auto rounded-[26px] bg-primary px-7 py-6.5">
                <Dialog role="alertdialog" className="flex flex-col gap-4 outline-none">
                    <Heading slot="title" className="font-display text-cartao font-bold text-primary">
                        Sua nota não foi salva
                    </Heading>
                    <p className="text-md text-tertiary">Se sair agora sem salvar, o que você escreveu se perde.</p>
                    <div className="flex flex-col gap-2.5">
                        <Button size="md" onClick={aoSalvarESair} isLoading={estaOcupado} showTextWhileLoading>
                            Salvar e sair
                        </Button>
                        <Button color="secondary-destructive" size="md" onClick={aoSairSemSalvar} isDisabled={estaOcupado}>
                            Sair sem salvar
                        </Button>
                        <Button color="tertiary" size="md" autoFocus onClick={aoContinuar} isDisabled={estaOcupado}>
                            Continuar escrevendo
                        </Button>
                    </div>
                </Dialog>
            </Modal>
        </ModalOverlay>
    );
}

/** Ao recarregar ou fechar a aba, o aviso é o do próprio navegador. */
function useAvisoDoNavegador(temMudancas: boolean) {
    useEffect(() => {
        if (!temMudancas) {
            return;
        }
        window.addEventListener("beforeunload", segurar);
        return () => window.removeEventListener("beforeunload", segurar);
    }, [temMudancas]);
}

function segurar(evento: BeforeUnloadEvent) {
    evento.preventDefault();
}
