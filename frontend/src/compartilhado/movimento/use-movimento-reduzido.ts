import { useSyncExternalStore } from "react";

const CONSULTA = "(prefers-reduced-motion: reduce)";

export function useMovimentoReduzido(): boolean {
    return useSyncExternalStore(assinar, prefereReduzido);
}

function consultar(): MediaQueryList | undefined {
    return typeof window.matchMedia === "function" ? window.matchMedia(CONSULTA) : undefined;
}

function prefereReduzido(): boolean {
    return consultar()?.matches ?? false;
}

function assinar(aoMudar: () => void) {
    const consulta = consultar();
    consulta?.addEventListener("change", aoMudar);
    return () => consulta?.removeEventListener("change", aoMudar);
}
