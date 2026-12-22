import { useMutation, useQueryClient } from "@tanstack/react-query";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { mostrarToast } from "@/compartilhado/toasts/fila-toasts";
import { type DadosSalvarConfigIa, salvarConfigIa } from "../api/chave-ia-api";
import type { ConfigIa } from "../tipos";
import { CHAVE_CONFIG_IA } from "./use-config-ia";

export function useSalvarConfigIa() {
    const queryClient = useQueryClient();

    // gcTime 0: os dados enviados carregam a chave e não ficam no cache.
    return useMutation<ConfigIa, ErroApi, DadosSalvarConfigIa>({
        mutationFn: salvarConfigIa,
        gcTime: 0,
        onSuccess: (config) => {
            queryClient.setQueryData(CHAVE_CONFIG_IA, config);
            avisarChaveSalva(config);
        },
    });
}

function avisarChaveSalva(config: ConfigIa) {
    const foiValidada = config.status === "valid";
    mostrarToast(foiValidada ? { tipo: "sucesso", titulo: "Chave validada e salva" } : { tipo: "info", titulo: "Chave salva sem verificação" });
}
