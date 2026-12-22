import { Label, Radio, RadioGroup } from "react-aria-components";
import { cx } from "@/utils/cx";
import { NOMES_PROVEDORES } from "../provedores";
import type { Provedor } from "../tipos";

const PROVEDORES = [
    { id: "anthropic", descricao: "Claude" },
    { id: "openai", descricao: "GPT" },
    { id: "xai", descricao: "Grok" },
    { id: "openai_compatible", descricao: "Gateway com endereço https" },
] as const;

type PropsSeletorProvedor = {
    valor: Provedor;
    aoMudar: (provedor: Provedor) => void;
};

export function SeletorProvedor({ valor, aoMudar }: PropsSeletorProvedor) {
    function aoEscolher(escolhido: string) {
        aoMudar(escolhido as Provedor);
    }

    return (
        <RadioGroup value={valor} onChange={aoEscolher} className="grid gap-3 sm:grid-cols-2">
            <Label className="font-display text-cartao font-bold text-primary sm:col-span-2">Provedor</Label>
            {PROVEDORES.map(({ id, descricao }) => (
                <Radio key={id} value={id} className={classesDoCartao}>
                    <span className="flex flex-col">
                        <span className="text-md font-semibold text-primary">{NOMES_PROVEDORES[id]}</span>
                        <span className="text-md text-tertiary">{descricao}</span>
                    </span>
                </Radio>
            ))}
        </RadioGroup>
    );
}

function classesDoCartao({ isSelected, isFocusVisible }: { isSelected: boolean; isFocusVisible: boolean }): string {
    return cx(
        "cursor-pointer rounded-[18px] px-4.5 py-3.5 ring-inset",
        isSelected ? "bg-brand-primary ring-[2.5px] ring-brand-solid" : "bg-primary ring-[1.5px] ring-primary",
        isFocusVisible && "outline-3 outline-offset-2 outline-focus-ring",
    );
}
