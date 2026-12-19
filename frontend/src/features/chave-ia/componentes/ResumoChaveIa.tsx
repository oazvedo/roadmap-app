import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import { useRemoverConfigIa } from "../hooks/use-remover-config-ia";
import { NOMES_PROVEDORES } from "../provedores";
import type { ConfigIa } from "../tipos";

const TITULOS = {
    valid: "Chave validada e salva",
    unverified: "Chave salva sem verificação",
    invalid: "Chave recusada pelo provedor",
};

const CORES_DOS_TITULOS = {
    valid: "text-success-primary",
    unverified: "text-primary",
    invalid: "text-error-primary",
};

type PropsResumoChaveIa = {
    config: ConfigIa;
    aoTrocar: () => void;
};

export function ResumoChaveIa({ config, aoTrocar }: PropsResumoChaveIa) {
    const remover = useRemoverConfigIa();
    const testadaEm = config.lastTestedAt ? new Date(config.lastTestedAt).toLocaleString("pt-BR") : "Nunca";

    function aoRemover() {
        remover.mutate();
    }

    return (
        <div className="flex flex-col gap-5 rounded-2xl border border-secondary bg-primary p-6 shadow-sm">
            <p role="status" className={`font-semibold ${CORES_DOS_TITULOS[config.status]}`}>
                {TITULOS[config.status]}
            </p>
            <dl className="grid gap-4 sm:grid-cols-2">
                <Dado rotulo="Provedor" valor={NOMES_PROVEDORES[config.provider]} />
                <Dado rotulo="Modelo" valor={config.model ?? "Não informado"} />
                <Dado rotulo="Chave" valor={config.maskedKey} />
                <Dado rotulo="Último teste" valor={testadaEm} />
                {config.baseUrl && <Dado rotulo="URL base" valor={config.baseUrl} />}
            </dl>
            {remover.error && <AvisoErro mensagem={remover.error.message} />}
            <div className="flex flex-wrap gap-3">
                <Button color="secondary" onClick={aoTrocar}>
                    Trocar chave
                </Button>
                <Button color="secondary-destructive" onClick={aoRemover} isLoading={remover.isPending}>
                    Remover chave
                </Button>
            </div>
        </div>
    );
}

type PropsDado = {
    rotulo: string;
    valor: string;
};

function Dado({ rotulo, valor }: PropsDado) {
    return (
        <div>
            <dt className="text-sm text-tertiary">{rotulo}</dt>
            <dd className="mt-1 font-mono text-sm break-all text-primary">{valor}</dd>
        </div>
    );
}
