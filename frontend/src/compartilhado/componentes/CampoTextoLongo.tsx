import { TextArea, TextField, type TextFieldProps } from "react-aria-components";
import { HintText } from "@/components/base/input/hint-text";
import { Label } from "@/components/base/input/label";

type PropsCampoTextoLongo = Omit<TextFieldProps, "children" | "className"> & {
    rotulo: string;
    erro?: string;
    linhas?: number;
    /** Só para leitor de tela, quando um título próximo já diz o que é. */
    escondeRotulo?: boolean;
};

export function CampoTextoLongo({ rotulo, erro, linhas = 3, escondeRotulo, ...props }: PropsCampoTextoLongo) {
    return (
        <TextField {...props} isInvalid={Boolean(erro)} className="flex w-full flex-col gap-1.5">
            <Label className={escondeRotulo ? "sr-only" : undefined}>{rotulo}</Label>
            <TextArea
                rows={linhas}
                className="field-sizing-content w-full resize-none rounded-2xl bg-primary px-4 py-3 text-md text-primary ring-[1.5px] ring-primary outline-focus-ring ring-inset invalid:ring-error focus-visible:outline-3 focus-visible:outline-offset-2"
            />
            {erro && <HintText isInvalid>{erro}</HintText>}
        </TextField>
    );
}
