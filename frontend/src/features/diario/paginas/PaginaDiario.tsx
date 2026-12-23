import { useState } from "react";
import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { FormularioNota } from "../componentes/FormularioNota";
import { NotasAnteriores } from "../componentes/NotasAnteriores";

export function PaginaDiario() {
    const [numeroDaPagina, setNumeroDaPagina] = useState(1);

    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Diário" apoio="Escreva o que fez e onde travou." />
            <div className="grid items-start gap-5 min-[960px]:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <FormularioNota aoSalvar={() => setNumeroDaPagina(1)} />
                <NotasAnteriores numeroDaPagina={numeroDaPagina} aoMudarPagina={setNumeroDaPagina} />
            </div>
        </div>
    );
}
