import { useState } from "react";
import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { AvisoNotaNaoSalva } from "../componentes/AvisoNotaNaoSalva";
import { FormularioNota } from "../componentes/FormularioNota";
import { NotasAnteriores } from "../componentes/NotasAnteriores";
import { useEdicaoDeNota } from "../hooks/use-edicao-de-nota";
import { useNovaNota } from "../hooks/use-nova-nota";

export function PaginaDiario() {
    const [numeroDaPagina, setNumeroDaPagina] = useState(1);
    const novaNota = useNovaNota(() => setNumeroDaPagina(1));
    const edicao = useEdicaoDeNota();

    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Diário" apoio="Escreva o que fez e onde travou." />
            <div className="grid items-start gap-5 min-[960px]:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
                <FormularioNota controle={novaNota} />
                <NotasAnteriores numeroDaPagina={numeroDaPagina} aoMudarPagina={setNumeroDaPagina} controle={edicao} />
            </div>
            <AvisoNotaNaoSalva rascunhos={[novaNota, edicao]} />
        </div>
    );
}
