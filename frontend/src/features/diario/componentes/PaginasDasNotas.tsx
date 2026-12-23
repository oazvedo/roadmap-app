import type { Pagina } from "@/compartilhado/api/pagina";
import { Button } from "@/components/base/buttons/button";
import type { Nota } from "../tipos";

type PropsPaginasDasNotas = {
    pagina: Pagina<Nota>;
    estaTrocando: boolean;
    aoMudarPagina: (numeroDaPagina: number) => void;
};

export function PaginasDasNotas({ pagina, estaTrocando, aoMudarPagina }: PropsPaginasDasNotas) {
    if (pagina.totalPages <= 1) {
        return null;
    }
    return (
        <nav aria-label="Páginas das notas" className="flex flex-wrap items-center justify-between gap-2.5">
            <Button color="secondary" size="md" isDisabled={estaTrocando || pagina.page <= 1} onClick={() => aoMudarPagina(pagina.page - 1)}>
                Anterior
            </Button>
            <span className="text-sm text-tertiary">
                Página {pagina.page} de {pagina.totalPages}
            </span>
            <Button color="secondary" size="md" isDisabled={estaTrocando || pagina.page >= pagina.totalPages} onClick={() => aoMudarPagina(pagina.page + 1)}>
                Próxima
            </Button>
        </nav>
    );
}
