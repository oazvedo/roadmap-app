import { type ReactNode, useState } from "react";
import { LogOut01, XClose } from "@untitledui/icons";
import { Button, Dialog, DialogTrigger, Heading, Modal, ModalOverlay } from "react-aria-components";
import { NavLink } from "react-router";
import { cx } from "@/utils/cx";
import { NumeroDeBloqueios } from "./NumeroDeBloqueios";
import { ITENS_DE_MAIS } from "./itens-do-menu";

const CLASSES_DO_ITEM =
    "flex min-h-12.5 w-full cursor-pointer items-center gap-3 rounded-full px-3.5 text-md text-primary outline-focus-ring focus-visible:outline-3";

export type PropsFolhaMais = {
    gatilho: ReactNode;
    email?: string;
    bloqueiosAbertos?: number;
    aoSair: () => void;
    estaSaindo: boolean;
};

export function FolhaMais({ gatilho, email, bloqueiosAbertos, aoSair, estaSaindo }: PropsFolhaMais) {
    const [estaAberta, setEstaAberta] = useState(false);

    return (
        <DialogTrigger isOpen={estaAberta} onOpenChange={setEstaAberta}>
            {gatilho}
            <ModalOverlay isDismissable className="folha-veu fixed inset-0 z-50 flex items-end bg-noite/50">
                <Modal className="folha w-full rounded-t-[28px] bg-primary px-3 pt-4 pb-[calc(0.875rem+env(safe-area-inset-bottom))]">
                    <Dialog className="outline-none">
                        <div className="flex items-center justify-between pb-1.5 pl-3.5">
                            <Heading slot="title" className="font-display text-cartao font-bold text-primary">
                                Mais
                            </Heading>
                            <Button
                                slot="close"
                                aria-label="Fechar"
                                className="flex size-11.5 cursor-pointer items-center justify-center rounded-full bg-tertiary text-primary outline-focus-ring focus-visible:outline-3"
                            >
                                <XClose aria-hidden="true" className="size-4.5" />
                            </Button>
                        </div>
                        <nav aria-label="Mais">
                            <ul>
                                {ITENS_DE_MAIS.map(({ para, nome, Icone, mostraBloqueiosAbertos }) => (
                                    <li key={para}>
                                        <NavLink
                                            to={para}
                                            onClick={() => setEstaAberta(false)}
                                            className={({ isActive }) => cx(CLASSES_DO_ITEM, isActive && "bg-ceu font-semibold")}
                                        >
                                            <Icone aria-hidden="true" className="size-5 shrink-0" />
                                            {nome}
                                            {mostraBloqueiosAbertos && <NumeroDeBloqueios total={bloqueiosAbertos} />}
                                        </NavLink>
                                    </li>
                                ))}
                                <li>
                                    <Button onPress={aoSair} isPending={estaSaindo} className={CLASSES_DO_ITEM}>
                                        <LogOut01 aria-hidden="true" className="size-5 shrink-0" />
                                        Sair
                                    </Button>
                                </li>
                            </ul>
                        </nav>
                        {email && <p className="px-3.5 pt-2 text-sm wrap-anywhere text-tertiary">{email}</p>}
                    </Dialog>
                </Modal>
            </ModalOverlay>
        </DialogTrigger>
    );
}
