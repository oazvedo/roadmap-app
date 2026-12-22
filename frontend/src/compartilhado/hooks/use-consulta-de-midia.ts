import { useCallback, useSyncExternalStore } from "react";

export function useConsultaDeMidia(consulta: string): boolean {
    const assinar = useCallback(
        (aoMudar: () => void) => {
            const lista = criarLista(consulta);
            lista?.addEventListener("change", aoMudar);
            return () => lista?.removeEventListener("change", aoMudar);
        },
        [consulta],
    );

    return useSyncExternalStore(assinar, () => criarLista(consulta)?.matches ?? false);
}

// O jsdom não tem matchMedia.
function criarLista(consulta: string): MediaQueryList | undefined {
    return typeof window.matchMedia === "function" ? window.matchMedia(consulta) : undefined;
}
