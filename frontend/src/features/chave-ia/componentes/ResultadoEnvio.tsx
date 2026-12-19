import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";

export type Resultado = { tipo: "erro"; mensagem: string } | { tipo: "confirmar"; mensagem: string };

type PropsResultadoEnvio = {
    resultado: Resultado;
    aoSalvarMesmoAssim: () => void;
};

export function ResultadoEnvio({ resultado, aoSalvarMesmoAssim }: PropsResultadoEnvio) {
    if (resultado.tipo === "erro") {
        return <AvisoErro mensagem={resultado.mensagem} />;
    }

    return (
        <div role="alert" className="flex flex-col items-start gap-3 rounded-xl border border-secondary bg-secondary px-4 py-3 text-sm text-primary">
            <span className="font-semibold">{resultado.mensagem}</span>
            <Button color="secondary" size="sm" onClick={aoSalvarMesmoAssim}>
                Salvar mesmo assim
            </Button>
        </div>
    );
}
