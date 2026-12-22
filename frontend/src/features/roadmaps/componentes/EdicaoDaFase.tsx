import { useState } from "react";
import { edicaoEmBranco, editarFase } from "../edicao";
import { mudouEmOutraAba, useSalvarFase } from "../hooks/use-salvar-fase";
import type { ConteudoFase, Fase } from "../tipos";
import { FormularioFase } from "./FormularioFase";

/** Editar a fase, ou escrever outra no lugar da rejeitada: em branco ou a partir dela. */
export type ModoDeEdicao = "editar" | "escrever" | "aproveitar";

type PropsEdicaoDaFase = {
    modo: ModoDeEdicao;
    roadmapId: string;
    fase: Fase;
    aoFechar: () => void;
};

export function EdicaoDaFase({ modo, roadmapId, fase, aoFechar }: PropsEdicaoDaFase) {
    // A fase pode ser relida enquanto a pessoa digita; a comparação é com a versão que ela abriu.
    const [versaoAberta] = useState(fase.updatedAt);
    const [conflitou, setConflitou] = useState(false);
    const salvar = useSalvarFase(roadmapId, fase.id);

    function aoSalvar(conteudo: ConteudoFase) {
        salvar.mutate({ conteudo, versao: versaoParaSalvar() }, { onSuccess: aoFechar, onError: (erro) => mudouEmOutraAba(erro) && setConflitou(true) });
    }

    function versaoParaSalvar(): string | undefined {
        if (modo !== "editar") {
            return undefined;
        }
        return conflitou ? fase.updatedAt : versaoAberta;
    }

    return (
        <FormularioFase
            titulo={modo === "editar" ? `Editar fase ${fase.order}` : `Escrever fase ${fase.order}`}
            fase={fase}
            inicial={modo === "escrever" ? edicaoEmBranco() : editarFase(fase)}
            estaSalvando={salvar.isPending}
            mensagemDeErro={salvar.error?.message}
            versaoSalva={conflitou ? fase : undefined}
            aoSalvar={aoSalvar}
            aoCancelar={aoFechar}
        />
    );
}
