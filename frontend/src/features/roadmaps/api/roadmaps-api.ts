import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { ConteudoFase, PedidoRoadmap, ResumoRoadmap, Roadmap, StatusTarefa } from "../tipos";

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

export function aceitarFase(roadmapId: string, faseId: string, arquivarAtivo: boolean): Promise<Roadmap> {
    return clienteHttp.post<Roadmap>(`/roadmaps/${roadmapId}/phases/${faseId}/accept`, { archiveActive: arquivarAtivo });
}

export function concluirFase(roadmapId: string, faseId: string): Promise<Roadmap> {
    return clienteHttp.post<Roadmap>(`/roadmaps/${roadmapId}/phases/${faseId}/complete`);
}

export function mudarStatusTarefa(roadmapId: string, tarefaId: string, status: StatusTarefa): Promise<Roadmap> {
    return clienteHttp.put<Roadmap>(`/roadmaps/${roadmapId}/tasks/${tarefaId}/status`, { status });
}

/** `versao` é o `updatedAt` que a pessoa tinha na tela ao começar a editar. */
export function editarFase(roadmapId: string, faseId: string, conteudo: ConteudoFase, versao: string): Promise<Roadmap> {
    return clienteHttp.put<Roadmap>(`/roadmaps/${roadmapId}/phases/${faseId}`, { ...conteudo, updatedAt: versao });
}
