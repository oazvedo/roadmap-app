import { CheckboxGroup } from "react-aria-components";
import { Button } from "@/components/base/buttons/button";
import { Checkbox } from "@/components/base/checkbox/checkbox";
import { Label } from "@/components/base/input/label";
import type { useTarefasEmCurso } from "@/features/roadmaps";

type PropsTarefasDaNota = {
    consulta: ReturnType<typeof useTarefasEmCurso>;
    selecionadas: string[];
    aoMudar: (tarefaIds: string[]) => void;
};

export function TarefasDaNota({ consulta, selecionadas, aoMudar }: PropsTarefasDaNota) {
    const { tarefas, estaCarregando, tentarNovamente } = consulta;

    if (estaCarregando) {
        return <p className="text-sm text-tertiary">Carregando as tarefas...</p>;
    }
    if (!tarefas) {
        return (
            <div role="alert" className="flex flex-wrap items-center gap-2.5 text-sm text-tertiary">
                <p>Não foi possível carregar as tarefas. A nota pode ser salva sem elas.</p>
                <Button color="secondary" size="md" onClick={tentarNovamente}>
                    Carregar as tarefas
                </Button>
            </div>
        );
    }
    if (tarefas.length === 0) {
        return <p className="text-sm text-tertiary">Sem tarefas nas fases em andamento do roadmap ativo para ligar a esta nota.</p>;
    }
    return (
        <CheckboxGroup value={selecionadas} onChange={aoMudar} className="flex w-full flex-col">
            <Label>Tarefas desta nota</Label>
            {tarefas.map((tarefa) => (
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
        </CheckboxGroup>
    );
}
