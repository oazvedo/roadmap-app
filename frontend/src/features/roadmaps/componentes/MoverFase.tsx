import { ArrowDown, ArrowUp } from "@untitledui/icons";
import { Button } from "@/components/base/buttons/button";
import { ordemAoMover } from "../andamento";
import type { Fase } from "../tipos";

type PropsMoverFase = {
    fases: Fase[];
    fase: Fase;
    estaEnviando: boolean;
    aoMover: (novaOrdem: string[]) => void;
};

export function MoverFase({ fases, fase, estaEnviando, aoMover }: PropsMoverFase) {
    const acima = ordemAoMover(fases, fase.id, -1);
    const abaixo = ordemAoMover(fases, fase.id, 1);

    return (
        <div className="flex gap-1 sm:ml-auto">
            {acima && (
                <Button
                    color="tertiary"
                    size="md"
                    className="size-11"
                    iconLeading={ArrowUp}
                    aria-label={`Mover fase ${fase.order} para cima`}
                    isDisabled={estaEnviando}
                    onClick={() => aoMover(acima)}
                />
            )}
            {abaixo && (
                <Button
                    color="tertiary"
                    size="md"
                    className="size-11"
                    iconLeading={ArrowDown}
                    aria-label={`Mover fase ${fase.order} para baixo`}
                    isDisabled={estaEnviando}
                    onClick={() => aoMover(abaixo)}
                />
            )}
        </div>
    );
}
