import type { ErroApi } from "@/compartilhado/api/erro-api";
import { Button } from "@/components/base/buttons/button";

const CODIGOS_DA_CHAVE = ["ai_not_configured", "invalid_key", "invalid_base_url", "quota_exceeded"];

type PropsFalhaGeracao = {
    erro: ErroApi;
    aoTentarDeNovo: () => void;
    aoMudarRespostas: () => void;
};

export function FalhaGeracao({ erro, aoTentarDeNovo, aoMudarRespostas }: PropsFalhaGeracao) {
    return (
        <div data-entrada="resposta" className="flex flex-col gap-4 rounded-[22px] bg-secondary px-5.5 py-5 text-md text-primary">
            <div role="alert">
                <strong className="font-semibold text-error-primary">{erro.message}</strong>
                <p>As suas respostas continuam aqui.</p>
            </div>
            <div className="flex flex-wrap gap-2.5">
                <Button size="md" onClick={aoTentarDeNovo}>
                    Tentar novamente
                </Button>
                {ehErroDaChave(erro) && (
                    <Button color="secondary" size="md" href="/configuracoes/ia">
                        Ver a chave de IA
                    </Button>
                )}
                <Button color="secondary" size="md" onClick={aoMudarRespostas}>
                    Mudar as respostas
                </Button>
            </div>
        </div>
    );
}

/** O problema está na chave de IA da pessoa, e tentar de novo sem mexer nela não resolve. */
export function ehErroDaChave(erro: ErroApi): boolean {
    return CODIGOS_DA_CHAVE.includes(erro.codigo);
}
