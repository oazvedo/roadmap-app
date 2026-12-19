import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { ConfigIa, Provedor } from "../tipos";

export type DadosSalvarConfigIa = {
    provider: Provedor;
    model?: string;
    baseUrl?: string;
    apiKey: string;
    saveEvenIfUnverified: boolean;
};

export function salvarConfigIa(dados: DadosSalvarConfigIa): Promise<ConfigIa> {
    return clienteHttp.put<ConfigIa>("/ai-config", dados);
}
