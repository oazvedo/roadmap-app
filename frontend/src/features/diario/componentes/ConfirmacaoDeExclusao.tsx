import { Button } from "@/components/base/buttons/button";

type PropsConfirmacaoDeExclusao = {
    aoExcluir: () => void;
    aoCancelar: () => void;
    estaExcluindo: boolean;
};

export function ConfirmacaoDeExclusao({ aoExcluir, aoCancelar, estaExcluindo }: PropsConfirmacaoDeExclusao) {
    return (
        <div role="alert" data-entrada="bloco" className="flex w-full flex-col gap-3.5 rounded-[22px] bg-secondary px-5.5 py-5 text-md text-primary">
            <p>
                <strong className="block font-semibold">Excluir esta nota?</strong>
                Ela sai do diário e das tarefas ligadas.
            </p>
            <div className="flex flex-wrap gap-2.5">
                <Button color="primary-destructive" size="md" onClick={aoExcluir} isLoading={estaExcluindo} showTextWhileLoading>
                    Excluir nota
                </Button>
                <Button color="secondary" size="md" autoFocus onClick={aoCancelar} isDisabled={estaExcluindo}>
                    Cancelar
                </Button>
            </div>
        </div>
    );
}
