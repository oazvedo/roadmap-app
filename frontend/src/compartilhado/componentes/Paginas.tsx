import type { MouseEvent } from "react";
import type { Pagina } from "@/compartilhado/api/pagina";
import { Button } from "@/components/base/buttons/button";

type PropsPaginas = {
    rotulo: string;
    pagina: Pagina<unknown>;
    estaTrocando: boolean;
    aoMudarPagina: (numeroDaPagina: number) => void;
};

export function Paginas({ rotulo, pagina, estaTrocando, aoMudarPagina }: PropsPaginas) {
    if (pagina.totalPages <= 1) {
        return null;
    }

    // Quem clica está no fim da lista: a página nova começa do começo dela.
    function mudarPagina(evento: MouseEvent, numeroDaPagina: number) {
        const lista = evento.currentTarget.closest("nav")?.parentElement;
        if (lista && lista.getBoundingClientRect().top < 0) {
            lista.scrollIntoView({ block: "start" });
        }
        aoMudarPagina(numeroDaPagina);
    }

    return (
        <nav aria-label={rotulo} className="flex flex-wrap items-center justify-between gap-2.5">
            <Button color="secondary" size="md" isDisabled={estaTrocando || pagina.page <= 1} onClick={(evento) => mudarPagina(evento, pagina.page - 1)}>
                Anterior
            </Button>
            <span className="text-sm text-tertiary">
                Página {pagina.page} de {pagina.totalPages}
            </span>
            <Button
                color="secondary"
                size="md"
                isDisabled={estaTrocando || pagina.page >= pagina.totalPages}
                onClick={(evento) => mudarPagina(evento, pagina.page + 1)}
            >
                Próxima
            </Button>
        </nav>
    );
}
