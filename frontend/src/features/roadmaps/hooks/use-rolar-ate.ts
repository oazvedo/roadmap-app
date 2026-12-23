import { useEffect, useRef } from "react";
import { useMovimentoReduzido } from "@/compartilhado/movimento/use-movimento-reduzido";

export function useRolarAte<Elemento extends HTMLElement>() {
    const elemento = useRef<Elemento>(null);
    const movimentoReduzido = useMovimentoReduzido();

    useEffect(() => {
        const peloTeclado = document.documentElement.dataset.interacao === "teclado";
        const rolagem = movimentoReduzido || peloTeclado ? "instant" : "smooth";
        elemento.current?.scrollIntoView({ block: "nearest", behavior: rolagem });
    }, [movimentoReduzido]);

    return elemento;
}
