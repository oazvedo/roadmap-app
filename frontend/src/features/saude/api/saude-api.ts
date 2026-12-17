import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Saude } from "../tipos";

/** A API responde 503 quando está de pé mas sem banco; o corpo continua sendo uma `Saude`. */
const STATUS_API_DEGRADADA = 503;

export async function buscarSaude(): Promise<Saude> {
    return clienteHttp.get<Saude>("/health", { statusAceitos: [STATUS_API_DEGRADADA] });
}
