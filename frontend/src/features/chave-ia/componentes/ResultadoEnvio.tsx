import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import type { ConfigIa } from "../tipos";

export type Resultado = { tipo: "salva"; config: ConfigIa } | { tipo: "erro"; mensagem: string } | { tipo: "confirmar"; mensagem: string };

type PropsResultadoEnvio = {
    resultado: Resultado;
    aoSalvarMesmoAssim: () => void;
};

export function ResultadoEnvio({ resultado, aoSalvarMesmoAssim }: PropsResultadoEnvio) {
    if (resultado.tipo === "erro") {
        return <AvisoErro mensagem={resultado.mensagem} />;
    }

    if (resultado.tipo === "confirmar") {
        return (
            <div role="alert" className="flex flex-col items-start gap-3 rounded-xl border border-secondary bg-secondary px-4 py-3 text-sm text-primary">
                <span className="font-semibold">{resultado.mensagem}</span>
                <Button color="secondary" size="sm" onClick={aoSalvarMesmoAssim}>
                    Salvar mesmo assim
                </Button>
            </div>
        );
    }

    const titulo = resultado.config.status === "valid" ? "Chave validada e salva" : "Chave salva sem verificação";

    return (
        <div role="status" className="text-sm text-success-primary">
            <p className="font-semibold">{titulo}</p>
            <p className="font-mono text-tertiary">{resultado.config.maskedKey}</p>
        </div>
    );
}
