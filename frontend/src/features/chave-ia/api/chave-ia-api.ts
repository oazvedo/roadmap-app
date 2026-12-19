import { clienteHttp } from "@/compartilhado/api/cliente-http";
import { ErroApi } from "@/compartilhado/api/erro-api";
import type { ConfigIa, Provedor } from "../tipos";

export type DadosSalvarConfigIa = {
    provider: Provedor;
    model?: string;
    baseUrl?: string;
    apiKey: string;
    saveEvenIfUnverified: boolean;
};

/** `null` quando a pessoa ainda não tem chave. */
export async function buscarConfigIa(): Promise<ConfigIa | null> {
    try {
        return await clienteHttp.get<ConfigIa>("/ai-config");
    } catch (erro) {
        if (erro instanceof ErroApi && erro.codigo === "ai_config_not_found") {
            return null;
        }
        throw erro;
    }
}

export function removerConfigIa(): Promise<void> {
    return clienteHttp.delete("/ai-config");
}

export function salvarConfigIa(dados: DadosSalvarConfigIa): Promise<ConfigIa> {
    return clienteHttp.put<ConfigIa>("/ai-config", dados);
}
