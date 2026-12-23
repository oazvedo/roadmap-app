import { CheckboxGroup } from "react-aria-components";
import { Button } from "@/components/base/buttons/button";
import { Checkbox } from "@/components/base/checkbox/checkbox";
import { Label } from "@/components/base/input/label";
import type { useTarefasEmCurso } from "@/features/roadmaps";
import { type TarefaLigavel, opcoesDeTarefa } from "../tarefas";

type PropsTarefasDaNota = {
    consulta: ReturnType<typeof useTarefasEmCurso>;
    selecionadas: string[];
    aoMudar: (tarefaIds: string[]) => void;
    /** As que a nota já tem continuam na lista, mesmo fora das oferecidas. */
    daNota?: TarefaLigavel[];
};

export function TarefasDaNota({ consulta, selecionadas, aoMudar, daNota = [] }: PropsTarefasDaNota) {
    const { tarefas, estaCarregando, tentarNovamente } = consulta;
    const opcoes = opcoesDeTarefa(tarefas ?? [], daNota);

    if (estaCarregando && opcoes.length === 0) {
        return <p className="text-sm text-tertiary">Carregando as tarefas...</p>;
    }
    if (!estaCarregando && !tarefas && opcoes.length === 0) {
        return <FalhaDasTarefas aoTentarNovamente={tentarNovamente} />;
    }
    if (opcoes.length === 0) {
        return <p className="text-sm text-tertiary">Sem tarefas nas fases em andamento do roadmap ativo para ligar a esta nota.</p>;
    }
    return (
        <CheckboxGroup value={selecionadas} onChange={aoMudar} className="flex w-full flex-col">
            <Label>Tarefas desta nota</Label>
            {opcoes.map((tarefa) => (
                <Checkbox
                    key={tarefa.id}
                    value={tarefa.id}
                    size="md"
                    className="min-h-11 cursor-pointer py-2.5 wrap-anywhere"
                    label={
                        <>
                            {tarefa.title}
                            {tarefa.status === "done" && " "}
                            {tarefa.status === "done" && <span className="text-tertiary">(concluída)</span>}
                        </>
                    }
                />
            ))}
            {!estaCarregando && !tarefas && <FalhaDasTarefas aoTentarNovamente={tentarNovamente} />}
        </CheckboxGroup>
    );
}

function FalhaDasTarefas({ aoTentarNovamente }: { aoTentarNovamente: () => void }) {
    return (
        <div role="alert" className="flex flex-wrap items-center gap-2.5 text-sm text-tertiary">
            <p>Não foi possível carregar as tarefas. A nota pode ser salva sem escolher outras.</p>
            <Button color="secondary" size="md" onClick={aoTentarNovamente}>
                Carregar as tarefas
            </Button>
        </div>
    );
}
