import { type FormEvent, useState } from "react";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { Recolhivel } from "@/compartilhado/componentes/Recolhivel";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import { useSalvarConfigIa } from "../hooks/use-salvar-config-ia";
import type { ConfigIa, Provedor } from "../tipos";
import { type Resultado, ResultadoEnvio } from "./ResultadoEnvio";
import { SeletorProvedor } from "./SeletorProvedor";

const MENSAGEM_SEM_CHAVE = "Informe a chave de API.";
const MENSAGEM_SEM_URL = "Informe a URL base do provedor.";
const MENSAGEM_SEM_MODELO = "Informe o modelo do provedor.";

type PropsFormularioChaveIa = {
    atual?: ConfigIa;
    aoSalvar: () => void;
    aoCancelar?: () => void;
    textoCancelar?: string;
};

export function FormularioChaveIa({ atual, aoSalvar, aoCancelar, textoCancelar = "Cancelar" }: PropsFormularioChaveIa) {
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

    // O modelo é de um provedor só: mantê-lo mandaria ao novo um nome que ele não conhece.
    function aoMudarProvedor(escolhido: Provedor) {
        setProvedor(escolhido);
        setModelo("");
        setResultado(null);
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

        if (usaUrlBase && modelo.trim() === "") {
            setResultado({ tipo: "erro", mensagem: MENSAGEM_SEM_MODELO });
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
        <form noValidate onSubmit={aoEnviar} className="flex flex-col gap-5.5 rounded-[26px] bg-primary px-5 py-5.5 sm:px-7 sm:py-6.5">
            <div className="flex max-w-165 flex-col gap-5.5">
                <SeletorProvedor valor={provedor} aoMudar={aoMudarProvedor} />
                {usaUrlBase && (
                    <>
                        <Input
                            label="URL base"
                            name="baseUrl"
                            placeholder="https://meu-gateway.exemplo.com/v1"
                            value={urlBase}
                            onChange={aoMudar(setUrlBase)}
                        />
                        <Input label="Modelo" name="model" placeholder="Nome do modelo no provedor" value={modelo} onChange={aoMudar(setModelo)} />
                    </>
                )}
                <Input
                    label="Chave de API"
                    type="password"
                    name="apiKey"
                    autoComplete="off"
                    value={chave}
                    onChange={aoMudar(setChave)}
                    placeholder="Cole a chave aqui"
                    hint="O app testa a chave antes de salvar. Depois, ela não aparece mais inteira."
                />
                {!usaUrlBase && (
                    <Recolhivel titulo="Escolher o modelo" comecaAberto={Boolean(atual?.model)}>
                        <Input
                            label="Modelo (opcional)"
                            name="model"
                            value={modelo}
                            onChange={aoMudar(setModelo)}
                            hint="Em branco, o app escolhe um modelo por você."
                        />
                    </Recolhivel>
                )}
                {resultado && <ResultadoEnvio resultado={resultado} aoSalvarMesmoAssim={aoSalvarMesmoAssim} />}
                <div className="flex flex-wrap gap-3">
                    <Button type="submit" size="md" isLoading={salvar.isPending} showTextWhileLoading>
                        Testar e salvar
                    </Button>
                    {aoCancelar && (
                        <Button color="tertiary" size="md" onClick={aoCancelar}>
                            {textoCancelar}
                        </Button>
                    )}
                </div>
            </div>
        </form>
    );
}
