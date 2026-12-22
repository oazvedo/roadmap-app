import { useEffect, useId, useRef } from "react";
import { Button } from "@/components/base/buttons/button";

type PropsConfirmarArquivamento = {
    aoConfirmar: () => void;
    aoCancelar: () => void;
};

export function ConfirmarArquivamento({ aoConfirmar, aoCancelar }: PropsConfirmarArquivamento) {
    const id = useId();
    const titulo = useRef<HTMLHeadingElement>(null);

    useEffect(() => titulo.current?.focus(), []);

    return (
        <section aria-labelledby={id} data-entrada="bloco" className="flex w-full flex-col gap-3.5 rounded-[22px] bg-primary px-5.5 py-5">
            <div>
                <h3 ref={titulo} id={id} tabIndex={-1} className="font-body font-semibold tracking-normal text-primary outline-none">
                    Você já tem um roadmap ativo
                </h3>
                <p className="text-tertiary">Só um fica ativo por vez. Se você aceitar esta fase, o outro é arquivado, e isso não pode ser desfeito.</p>
            </div>
            <div className="flex flex-wrap gap-2.5">
                <Button size="md" onClick={aoConfirmar}>
                    Arquivar o outro e aceitar
                </Button>
                <Button color="secondary" size="md" onClick={aoCancelar}>
                    Cancelar
                </Button>
            </div>
        </section>
    );
}
