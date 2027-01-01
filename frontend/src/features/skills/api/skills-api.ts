import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Pagina } from "@/compartilhado/api/pagina";
import type { ResumoSkills, Skill } from "../tipos";

const TAMANHO_DA_PAGINA = 20;

function caminhoDasSkills(roadmapId: string, faseId: string): string {
    return `/roadmaps/${roadmapId}/phases/${faseId}/skills`;
}

export function listarSkills(roadmapId: string, faseId: string, numeroDaPagina: number): Promise<Pagina<Skill>> {
    return clienteHttp.get<Pagina<Skill>>(`${caminhoDasSkills(roadmapId, faseId)}?page=${numeroDaPagina}&pageSize=${TAMANHO_DA_PAGINA}`);
}

export function resumirSkills(roadmapId: string, faseId: string): Promise<ResumoSkills> {
    return clienteHttp.get<ResumoSkills>(`${caminhoDasSkills(roadmapId, faseId)}/summary`);
}
