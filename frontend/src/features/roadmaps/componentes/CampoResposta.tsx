import { type FormEvent, useState } from "react";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import { useRolarAte } from "../hooks/use-rolar-ate";

type PropsCampoResposta = {
    rotulo: string;
    exemplo: string;
    valorInicial: string;
    validar: (resposta: string) => string | undefined;
    aoResponder: (resposta: string) => void;
};

export function CampoResposta({ rotulo, exemplo, valorInicial, validar, aoResponder }: PropsCampoResposta) {
    const [resposta, setResposta] = useState(valorInicial);
    const [erro, setErro] = useState<string>();
    const formulario = useRolarAte<HTMLFormElement>();

    function aoMudar(valor: string) {
        setResposta(valor);
        setErro(undefined);
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        const problema = validar(resposta);
        if (problema) {
            setErro(problema);
            return;
        }
        aoResponder(resposta.trim());
    }

    return (
        <form ref={formulario} noValidate onSubmit={aoEnviar} className="flex scroll-mb-4 flex-col gap-2 border-t border-secondary pt-5">
            <div className="flex flex-wrap items-end gap-3">
                <div className="flex-1 basis-[260px]">
                    <Input autoFocus label={rotulo} placeholder={exemplo} autoComplete="off" value={resposta} onChange={aoMudar} isInvalid={Boolean(erro)} />
                </div>
                <Button type="submit" size="lg">
                    Enviar
                </Button>
            </div>
            {erro && (
                <p role="alert" className="text-md text-error-primary">
                    {erro}
                </p>
            )}
        </form>
    );
}
