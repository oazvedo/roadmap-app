import { AlertCircle } from "@untitledui/icons";
import { EmptyState } from "@/components/application/empty-state/empty-state";
import { Button } from "@/components/base/buttons/button";

type PropsEstadoErro = {
    titulo: string;
    mensagem: string;
    aoTentarNovamente: () => void;
};

export function EstadoErro({ titulo, mensagem, aoTentarNovamente }: PropsEstadoErro) {
    return (
        <EmptyState role="alert" size="md" className="gap-2 py-12">
            <EmptyState.FeaturedIcon icon={AlertCircle} color="error" theme="light" />
            <p className="text-lg font-semibold text-primary">{titulo}</p>
            <EmptyState.Description>{mensagem}</EmptyState.Description>
            <EmptyState.Footer className="mt-4">
                <Button onClick={aoTentarNovamente}>Tentar novamente</Button>
            </EmptyState.Footer>
        </EmptyState>
    );
}
