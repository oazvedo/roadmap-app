import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { Bloqueio, ResultadoAnalise, ResumoBloqueios, StatusBloqueio } from "../tipos";

export function listarBloqueios(status: StatusBloqueio, numeroDaPagina: number, tamanhoDaPagina: number): Promise<Pagina<Bloqueio>> {
    return clienteHttp.get<Pagina<Bloqueio>>(`/blockers?status=${status}&page=${numeroDaPagina}&pageSize=${tamanhoDaPagina}`);
}

export function buscarResumo(): Promise<ResumoBloqueios> {
    return clienteHttp.get<ResumoBloqueios>("/blockers/summary");
}

export function resolverBloqueio(id: string): Promise<Bloqueio> {
    return clienteHttp.post<Bloqueio>(`/blockers/${id}/resolve`);
}

export function analisarProgresso(chaveIdempotencia: string): Promise<ResultadoAnalise> {
    return clienteHttp.post<ResultadoAnalise>("/blockers/analyses", undefined, { chaveIdempotencia });
}
