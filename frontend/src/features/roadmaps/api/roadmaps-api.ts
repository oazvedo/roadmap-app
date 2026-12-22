import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { PedidoRoadmap, ResumoRoadmap, Roadmap } from "../tipos";

const TAMANHO_DA_PAGINA = 100;

export type DadosGerarRoadmap = {
    pedido: PedidoRoadmap;
    chaveIdempotencia: string;
    sinal: AbortSignal;
};

export function gerarRoadmap({ pedido, chaveIdempotencia, sinal }: DadosGerarRoadmap): Promise<Roadmap> {
    return clienteHttp.post<Roadmap>("/roadmaps", pedido, { chaveIdempotencia, sinal });
}

export function buscarRoadmap(id: string): Promise<Roadmap> {
    return clienteHttp.get<Roadmap>(`/roadmaps/${id}`);
}

/** Do mais novo para o mais antigo. */
export function listarRoadmaps(numeroDaPagina: number): Promise<Pagina<ResumoRoadmap>> {
    return clienteHttp.get<Pagina<ResumoRoadmap>>(`/roadmaps?page=${numeroDaPagina}&pageSize=${TAMANHO_DA_PAGINA}`);
}
