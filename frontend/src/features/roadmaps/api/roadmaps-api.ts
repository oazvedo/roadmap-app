import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { PedidoRoadmap, ResumoRoadmap, Roadmap } from "../tipos";

export type DadosGerarRoadmap = {
    pedido: PedidoRoadmap;
    chaveIdempotencia: string;
    sinal: AbortSignal;
};

export function gerarRoadmap({ pedido, chaveIdempotencia, sinal }: DadosGerarRoadmap): Promise<Roadmap> {
    return clienteHttp.post<Roadmap>("/roadmaps", pedido, { chaveIdempotencia, sinal });
}

/** `null` quando a pessoa ainda não tem roadmap. */
export async function buscarRoadmapMaisRecente(): Promise<Roadmap | null> {
    const pagina = await clienteHttp.get<Pagina<ResumoRoadmap>>("/roadmaps?page=1&pageSize=1");
    if (pagina.items.length === 0) {
        return null;
    }
    return clienteHttp.get<Roadmap>(`/roadmaps/${pagina.items[0].id}`);
}
