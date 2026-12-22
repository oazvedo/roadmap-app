import { useState } from "react";
import { editarFase } from "../edicao";
import { mudouEmOutraAba, useSalvarFase } from "../hooks/use-salvar-fase";
import type { ConteudoFase, Fase } from "../tipos";
import { FormularioFase } from "./FormularioFase";

type PropsEdicaoDaFase = {
    roadmapId: string;
    fase: Fase;
    aoFechar: () => void;
};

export function EdicaoDaFase({ roadmapId, fase, aoFechar }: PropsEdicaoDaFase) {
    // A fase pode ser relida enquanto a pessoa digita; a comparação é com a versão que ela abriu.
    const [versaoAberta] = useState(fase.updatedAt);
    const [conflitou, setConflitou] = useState(false);
    const salvar = useSalvarFase(roadmapId, fase.id);

    function aoSalvar(conteudo: ConteudoFase) {
        const versao = conflitou ? fase.updatedAt : versaoAberta;
        salvar.mutate({ conteudo, versao }, { onSuccess: aoFechar, onError: (erro) => mudouEmOutraAba(erro) && setConflitou(true) });
    }

    return (
        <FormularioFase
            titulo={`Editar fase ${fase.order}`}
            fase={fase}
            inicial={editarFase(fase)}
            estaSalvando={salvar.isPending}
            mensagemDeErro={salvar.error?.message}
            versaoSalva={conflitou ? fase : undefined}
            aoSalvar={aoSalvar}
            aoCancelar={aoFechar}
        />
    );
}
