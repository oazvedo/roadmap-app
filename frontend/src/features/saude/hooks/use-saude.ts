import { useQuery } from "@tanstack/react-query";
import { buscarSaude } from "../api/saude-api";

export function useSaude() {
    return useQuery({ queryKey: ["saude"], queryFn: buscarSaude });
}
