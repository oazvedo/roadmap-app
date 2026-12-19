import { type FormEvent, useState } from "react";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import { useSalvarConfigIa } from "../hooks/use-salvar-config-ia";
import type { ConfigIa, Provedor } from "../tipos";
import { type Resultado, ResultadoEnvio } from "./ResultadoEnvio";
import { SeletorProvedor } from "./SeletorProvedor";

const MENSAGEM_SEM_CHAVE = "Informe a chave de API.";
const MENSAGEM_SEM_URL = "Informe a URL base do provedor.";

type PropsFormularioChaveIa = {
    atual?: ConfigIa;
    aoSalvar: () => void;
    aoCancelar?: () => void;
};

export function FormularioChaveIa({ atual, aoSalvar, aoCancelar }: PropsFormularioChaveIa) {
    const [provedor, setProvedor] = useState<Provedor>(atual?.provider ?? "anthropic");
    const [modelo, setModelo] = useState(atual?.model ?? "");
    const [urlBase, setUrlBase] = useState(atual?.baseUrl ?? "");
    const [chave, setChave] = useState("");
    const [resultado, setResultado] = useState<Resultado | null>(null);
    const salvar = useSalvarConfigIa();
    const usaUrlBase = provedor === "openai_compatible";

    function aoMudar<Valor>(guardar: (valor: Valor) => void) {
        return (valor: Valor) => {
            guardar(valor);
            setResultado(null);
        };
    }

    function enviar(salvarSemVerificar: boolean) {
        if (chave.trim() === "") {
            setResultado({ tipo: "erro", mensagem: MENSAGEM_SEM_CHAVE });
            return;
        }

        if (usaUrlBase && urlBase.trim() === "") {
            setResultado({ tipo: "erro", mensagem: MENSAGEM_SEM_URL });
            return;
        }

        const dados = {
            provider: provedor,
            model: modelo.trim() || undefined,
            baseUrl: usaUrlBase ? urlBase.trim() : undefined,
            apiKey: chave.trim(),
            saveEvenIfUnverified: salvarSemVerificar,
        };
        setResultado(null);
        salvar.mutate(dados, { onSuccess: aoConcluir, onError: aoFalhar });
    }

    function aoConcluir() {
        setChave("");
        salvar.reset();
        aoSalvar();
    }

    // A chave só continua no campo enquanto a pessoa pode confirmar o envio.
    function aoFalhar(erro: ErroApi) {
        if (erro.podeSalvarMesmoAssim) {
            setResultado({ tipo: "confirmar", mensagem: erro.message });
        } else {
            setChave("");
            setResultado({ tipo: "erro", mensagem: erro.message });
        }
        salvar.reset();
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        enviar(false);
    }

    function aoSalvarMesmoAssim() {
        enviar(true);
    }

    return (
        <form noValidate onSubmit={aoEnviar} className="flex flex-col gap-5 rounded-2xl border border-secondary bg-primary p-6 shadow-sm">
            <SeletorProvedor valor={provedor} aoMudar={aoMudar(setProvedor)} />
            {usaUrlBase && (
                <Input label="URL base" name="baseUrl" placeholder="https://meu-gateway.exemplo.com/v1" value={urlBase} onChange={aoMudar(setUrlBase)} />
            )}
            <Input
                label="Chave de API"
                type="password"
                name="apiKey"
                autoComplete="off"
                value={chave}
                onChange={aoMudar(setChave)}
                hint="Depois de salva, a chave nunca mais aparece inteira, nem para você."
            />
            <Input label="Modelo (opcional)" name="model" value={modelo} onChange={aoMudar(setModelo)} />
            {resultado && <ResultadoEnvio resultado={resultado} aoSalvarMesmoAssim={aoSalvarMesmoAssim} />}
            <div className="flex flex-wrap gap-3">
                <Button type="submit" size="lg" isLoading={salvar.isPending} showTextWhileLoading>
                    Testar e salvar
                </Button>
                {aoCancelar && (
                    <Button color="secondary" size="lg" onClick={aoCancelar}>
                        Cancelar
                    </Button>
                )}
            </div>
        </form>
    );
}
