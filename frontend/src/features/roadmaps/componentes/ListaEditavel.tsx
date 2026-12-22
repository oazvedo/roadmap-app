import { useId, useRef } from "react";
import { flushSync } from "react-dom";
import { Plus, XClose } from "@untitledui/icons";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { HintText } from "@/components/base/input/hint-text";
import { type ItemEditado, novoItem } from "../edicao";

type PropsListaEditavel = {
    titulo: string;
    /** Um item, em minúsculas: "tarefa". */
    nomeDoItem: string;
    itens: ItemEditado[];
    limites: { itens: number; caracteres: number };
    erro?: string;
    aoMudar: (itens: ItemEditado[]) => void;
};

export function ListaEditavel({ titulo, nomeDoItem, itens, limites, erro, aoMudar }: PropsListaEditavel) {
    const id = useId();
    const lista = useRef<HTMLFieldSetElement>(null);
    const textoDoBotao = `Adicionar ${nomeDoItem}`;

    function escrever(chave: string, texto: string) {
        aoMudar(itens.map((item) => (item.chave === chave ? { ...item, texto: texto.replaceAll("\n", " ") } : item)));
    }

    function adicionar() {
        mudarEFocar([...itens, novoItem()], itens.length);
    }

    function remover(posicao: number) {
        mudarEFocar(
            itens.filter((_, indice) => indice !== posicao),
            Math.max(posicao - 1, 0),
        );
    }

    // O campo focado saiu da tela ou ainda não existe.
    function mudarEFocar(novos: ItemEditado[], posicao: number) {
        flushSync(() => aoMudar(novos));
        const campos = lista.current?.querySelectorAll("textarea");
        const alvo = campos?.[posicao] ?? lista.current?.querySelector("button");
        alvo?.focus();
    }

    return (
        <fieldset ref={lista} aria-describedby={erro ? id : undefined} className="flex min-w-0 flex-col gap-2">
            <legend className="mb-2 font-semibold text-primary">{titulo}</legend>
            {itens.map((item, indice) => (
                <div key={item.chave} className="flex items-center gap-1.5">
                    <CampoTextoLongo
                        rotulo={`${maiuscula(nomeDoItem)} ${indice + 1}`}
                        escondeRotulo
                        linhas={1}
                        autoComplete="off"
                        maxLength={limites.caracteres}
                        value={item.texto}
                        onChange={(texto) => escrever(item.chave, texto)}
                    />
                    <button
                        type="button"
                        aria-label={`Remover ${nomeDoItem} ${indice + 1}`}
                        onClick={() => remover(indice)}
                        className="flex size-11 shrink-0 cursor-pointer items-center justify-center rounded-full text-tertiary outline-focus-ring hover:bg-secondary_hover focus-visible:outline-3"
                    >
                        <XClose aria-hidden="true" className="size-5" />
                    </button>
                </div>
            ))}
            {erro && (
                <HintText id={id} isInvalid>
                    {erro}
                </HintText>
            )}
            {itens.length < limites.itens && (
                <Button color="tertiary" size="md" iconLeading={Plus} className="self-start" onClick={adicionar}>
                    {textoDoBotao}
                </Button>
            )}
        </fieldset>
    );
}

function maiuscula(texto: string): string {
    return texto.charAt(0).toUpperCase() + texto.slice(1);
}
