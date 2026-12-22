import { type ChangeEvent, type ReactNode, useId } from "react";
import { ChevronDown } from "@untitledui/icons";
import { cx } from "@/utils/cx";

type Opcao = {
    valor: string;
    texto: string;
};

type PropsCampoSelecao = {
    rotulo: string;
    valor: string;
    opcoes: Opcao[];
    aoMudar: (valor: string) => void;
    icone?: ReactNode;
    className?: string;
};

export function CampoSelecao({ rotulo, valor, opcoes, aoMudar, icone, className }: PropsCampoSelecao) {
    const id = useId();

    function aoEscolher(evento: ChangeEvent<HTMLSelectElement>) {
        aoMudar(evento.target.value);
    }

    return (
        <div className={cx("flex flex-col gap-1.5", className)}>
            <label htmlFor={id} className="text-md font-semibold text-primary">
                {rotulo}
            </label>
            <div className="relative flex items-center text-primary">
                {icone && <span className="pointer-events-none absolute left-4">{icone}</span>}
                <select
                    id={id}
                    value={valor}
                    onChange={aoEscolher}
                    className={cx(
                        "min-h-12.5 w-full cursor-pointer appearance-none rounded-2xl bg-primary py-2 pr-11 text-md text-ellipsis ring-[1.5px] ring-primary outline-focus-ring ring-inset focus-visible:outline-3 focus-visible:outline-offset-2",
                        icone ? "pl-13" : "pl-4",
                    )}
                >
                    {opcoes.map((opcao) => (
                        <option key={opcao.valor} value={opcao.valor}>
                            {opcao.texto}
                        </option>
                    ))}
                </select>
                <ChevronDown aria-hidden="true" className="pointer-events-none absolute right-4 size-5" />
            </div>
        </div>
    );
}
