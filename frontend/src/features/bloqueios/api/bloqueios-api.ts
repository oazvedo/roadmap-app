import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { Bloqueio, StatusBloqueio } from "../tipos";

export function listarBloqueios(status: StatusBloqueio, numeroDaPagina: number, tamanhoDaPagina: number): Promise<Pagina<Bloqueio>> {
    return clienteHttp.get<Pagina<Bloqueio>>(`/blockers?status=${status}&page=${numeroDaPagina}&pageSize=${tamanhoDaPagina}`);
}

export function resolverBloqueio(id: string): Promise<Bloqueio> {
    return clienteHttp.post<Bloqueio>(`/blockers/${id}/resolve`);
}
