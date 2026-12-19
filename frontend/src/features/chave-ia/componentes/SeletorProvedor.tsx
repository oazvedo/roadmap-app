import { Asterisk01, Code02, Cube01, XClose } from "@untitledui/icons";
import { Label, Radio, RadioGroup } from "react-aria-components";
import { cx } from "@/utils/cx";
import type { Provedor } from "../tipos";

const PROVEDORES = [
    { id: "anthropic", nome: "Anthropic", descricao: "Claude", Icone: Asterisk01 },
    { id: "openai", nome: "OpenAI", descricao: "GPT", Icone: Cube01 },
    { id: "xai", nome: "xAI", descricao: "Grok", Icone: XClose },
    { id: "openai_compatible", nome: "Compatível com OpenAI", descricao: "Gateway com endereço https", Icone: Code02 },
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
        <RadioGroup value={valor} onChange={aoEscolher} className="grid gap-2.5 sm:grid-cols-2">
            <Label className="text-sm font-medium text-secondary sm:col-span-2">Provedor</Label>
            {PROVEDORES.map(({ id, nome, descricao, Icone }) => (
                <Radio key={id} value={id} className={classesDoCartao}>
                    <span aria-hidden="true" className="flex size-10 shrink-0 items-center justify-center rounded-lg border border-secondary bg-primary">
                        <Icone className="size-5 text-fg-primary" />
                    </span>
                    <span className="flex flex-col">
                        <span className="text-sm font-semibold text-primary">{nome}</span>
                        <span className="text-xs text-tertiary">{descricao}</span>
                    </span>
                </Radio>
            ))}
        </RadioGroup>
    );
}

function classesDoCartao({ isSelected, isFocusVisible }: { isSelected: boolean; isFocusVisible: boolean }): string {
    return cx(
        "flex cursor-pointer items-center gap-3 rounded-lg border p-3.5",
        isSelected ? "border-fg-primary bg-secondary" : "border-secondary bg-primary",
        isFocusVisible && "outline-2 outline-offset-2 outline-focus-ring",
    );
}
