import { useConsultaDeMidia } from "../hooks/use-consulta-de-midia";

export function useMovimentoReduzido(): boolean {
    return useConsultaDeMidia("(prefers-reduced-motion: reduce)");
}
