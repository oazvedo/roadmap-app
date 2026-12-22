import { useEffect, useRef } from "react";
import { type DadosToast, fecharToast } from "./fila-toasts";

const DURACAO_MS = 5_000;
const DURACAO_COM_ACAO_MS = 8_000;

export function useFecharSozinho({ id, tipo, acao }: DadosToast, estaPausado: boolean) {
    const restanteMs = useRef(acao ? DURACAO_COM_ACAO_MS : DURACAO_MS);

    useEffect(() => {
        if (tipo === "erro" || estaPausado) {
            return;
        }

        const inicio = Date.now();
        const relogio = setTimeout(() => fecharToast(id), restanteMs.current);
        return () => {
            clearTimeout(relogio);
            restanteMs.current -= Date.now() - inicio;
        };
    }, [id, tipo, estaPausado]);
}
