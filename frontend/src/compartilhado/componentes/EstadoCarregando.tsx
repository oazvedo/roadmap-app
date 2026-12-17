import { LoadingIndicator } from "@/components/application/loading-indicator/loading-indicator";

type PropsEstadoCarregando = {
    mensagem: string;
};

export function EstadoCarregando({ mensagem }: PropsEstadoCarregando) {
    return (
        <div role="status" className="flex justify-center py-12">
            <LoadingIndicator label={mensagem} />
        </div>
    );
}
