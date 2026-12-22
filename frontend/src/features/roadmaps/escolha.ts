import { listarRoadmaps } from "./api/roadmaps-api";
import type { ResumoRoadmap } from "./tipos";

export type EscolhaRoadmap = {
    /** `null` quando a pessoa ainda não tem roadmap. */
    idPrincipal: string | null;
    /** Rascunho mais recente, quando o principal é o roadmap ativo. */
    idRascunho: string | null;
};

/** O ativo; sem ele, o rascunho mais recente; sem nenhum dos dois, o último roadmap. */
export async function escolherRoadmap(): Promise<EscolhaRoadmap> {
    let maisRecente: ResumoRoadmap | undefined;
    let rascunho: ResumoRoadmap | undefined;
    let totalDePaginas = 1;

    for (let numero = 1; numero <= totalDePaginas; numero++) {
        const pagina = await listarRoadmaps(numero);
        totalDePaginas = pagina.totalPages;
        maisRecente ??= pagina.items[0];
        rascunho ??= pagina.items.find((roadmap) => roadmap.status === "draft");
        const ativo = pagina.items.find((roadmap) => roadmap.status === "active");
        if (ativo) {
            return { idPrincipal: ativo.id, idRascunho: rascunho?.id ?? null };
        }
    }
    return { idPrincipal: rascunho?.id ?? maisRecente?.id ?? null, idRascunho: null };
}
