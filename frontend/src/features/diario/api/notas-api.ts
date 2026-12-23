import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { EntradaNota, Nota } from "../tipos";

const TAMANHO_DA_PAGINA = 20;

export type DadosCriarNota = {
    entrada: EntradaNota;
    chaveIdempotencia: string;
};

/** Da data mais recente para a mais antiga. */
export function listarNotas(numeroDaPagina: number, tarefaId?: string): Promise<Pagina<Nota>> {
    const filtro = tarefaId ? `&taskId=${tarefaId}` : "";
    return clienteHttp.get<Pagina<Nota>>(`/notes?page=${numeroDaPagina}&pageSize=${TAMANHO_DA_PAGINA}${filtro}`);
}

export function atualizarNota(id: string, entrada: EntradaNota): Promise<Nota> {
    return clienteHttp.put<Nota>(`/notes/${id}`, entrada);
}

export function excluirNota(id: string): Promise<void> {
    return clienteHttp.delete(`/notes/${id}`);
}

export function criarNota({ entrada, chaveIdempotencia }: DadosCriarNota): Promise<Nota> {
    return clienteHttp.post<Nota>("/notes", entrada, { chaveIdempotencia });
}
