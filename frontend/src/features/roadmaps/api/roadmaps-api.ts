import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { PedidoRoadmap, Roadmap } from "../tipos";

export type DadosGerarRoadmap = {
    pedido: PedidoRoadmap;
    chaveIdempotencia: string;
    sinal: AbortSignal;
};

export function gerarRoadmap({ pedido, chaveIdempotencia, sinal }: DadosGerarRoadmap): Promise<Roadmap> {
    return clienteHttp.post<Roadmap>("/roadmaps", pedido, { chaveIdempotencia, sinal });
}
