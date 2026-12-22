import { Label, Radio, RadioGroup } from "react-aria-components";
import { CampoSelecao } from "@/compartilhado/componentes/CampoSelecao";
import { cx } from "@/utils/cx";
import type { Provedor } from "../tipos";
import { LogoProvedor } from "./LogoProvedor";

const PROVEDORES = [
    { id: "anthropic", nome: "Anthropic", complemento: "Claude", texto: "Anthropic (Claude)" },
    { id: "openai", nome: "OpenAI", complemento: "GPT", texto: "OpenAI (GPT)" },
    { id: "xai", nome: "xAI", complemento: "Grok", texto: "xAI (Grok)" },
    { id: "openai_compatible", nome: "Compatível", complemento: "com OpenAI", texto: "Compatível com OpenAI" },
] as const;

const OPCOES = PROVEDORES.map(({ id, texto }) => ({ valor: id, texto }));

type PropsSeletorProvedor = {
    valor: Provedor;
    aoMudar: (provedor: Provedor) => void;
};

export function SeletorProvedor({ valor, aoMudar }: PropsSeletorProvedor) {
    function aoEscolher(escolhido: string) {
        aoMudar(escolhido as Provedor);
    }

    return (
        <>
            <CampoSelecao
                rotulo="Provedor"
                valor={valor}
                opcoes={OPCOES}
                aoMudar={aoEscolher}
                icone={<LogoProvedor provedor={valor} className="size-5.5" />}
                className="min-[960px]:hidden"
            />
            <RadioGroup value={valor} onChange={aoEscolher} className="hidden grid-cols-4 gap-x-2.5 gap-y-2 min-[960px]:grid">
                <Label className="col-span-4 text-md font-semibold text-primary">Provedor</Label>
                {PROVEDORES.map(({ id, nome, complemento }) => (
                    <Radio key={id} value={id} className={classesDoCartao}>
                        <LogoProvedor provedor={id} className="mb-3 size-7" />
                        <span className="font-semibold">{nome}</span> <span className="text-tertiary">{complemento}</span>
                    </Radio>
                ))}
            </RadioGroup>
        </>
    );
}

function classesDoCartao({ isSelected, isFocusVisible }: { isSelected: boolean; isFocusVisible: boolean }): string {
    return cx(
        "flex cursor-pointer flex-col items-center rounded-[18px] px-1.5 pt-4.5 pb-3.5 text-md text-primary ring-inset",
        isSelected ? "bg-brand-primary ring-[2.5px] ring-brand-solid" : "bg-primary ring-[1.5px] ring-secondary hover:ring-primary",
        isFocusVisible && "outline-3 outline-offset-2 outline-focus-ring",
    );
}
