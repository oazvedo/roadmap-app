import { ErroApi } from "./erro-api";

const STATUS_SEM_CONTEUDO = 204;

type OpcoesGet = {
    /** Status de erro cujo corpo é uma resposta válida, como o 503 do /health. */
    statusAceitos?: number[];
};

type OpcoesPost = {
    chaveIdempotencia?: string;
    sinal?: AbortSignal;
};

/** Corpo de erro padrão do backend. */
type CorpoErro = {
    error: { code: string; message: string; canSaveAnyway?: boolean };
};

export const clienteHttp = { get, post, put, delete: apagar };

async function get<Resposta>(caminho: string, opcoes: OpcoesGet = {}): Promise<Resposta> {
    const resposta = await enviar(caminho, { method: "GET" });
    const statusAceitos = opcoes.statusAceitos ?? [];

    if (resposta.ok || statusAceitos.includes(resposta.status)) {
        return resposta.json();
    }

    throw await converterErro(resposta);
}

function post<Resposta = void>(caminho: string, corpo?: unknown, opcoes: OpcoesPost = {}): Promise<Resposta> {
    return enviarCorpo<Resposta>("POST", caminho, corpo, opcoes);
}

function put<Resposta = void>(caminho: string, corpo: unknown): Promise<Resposta> {
    return enviarCorpo<Resposta>("PUT", caminho, corpo);
}

async function apagar(caminho: string): Promise<void> {
    const resposta = await enviar(caminho, { method: "DELETE" });

    if (!resposta.ok) {
        throw await converterErro(resposta);
    }
}

async function enviarCorpo<Resposta>(metodo: "POST" | "PUT", caminho: string, corpo: unknown, opcoes: OpcoesPost = {}): Promise<Resposta> {
    const cabecalhos = new Headers({ "Content-Type": "application/json" });
    if (opcoes.chaveIdempotencia) {
        cabecalhos.set("Idempotency-Key", opcoes.chaveIdempotencia);
    }

    const resposta = await enviar(caminho, {
        method: metodo,
        headers: cabecalhos,
        signal: opcoes.sinal,
        body: corpo === undefined ? undefined : JSON.stringify(corpo),
    });

    if (!resposta.ok) {
        throw await converterErro(resposta);
    }

    if (resposta.status === STATUS_SEM_CONTEUDO) {
        return undefined as Resposta;
    }

    return resposta.json();
}

async function enviar(caminho: string, init: RequestInit): Promise<Response> {
    try {
        return await fetch(`${import.meta.env.VITE_API_BASE_URL}${caminho}`, { ...init, credentials: "include" });
    } catch {
        throw new ErroApi({
            codigo: "sem_conexao",
            mensagem: "Não foi possível conectar ao servidor. Verifique sua conexão e tente novamente.",
        });
    }
}

async function converterErro(resposta: Response): Promise<ErroApi> {
    const corpo: unknown = await resposta.json().catch(() => null);

    if (ehCorpoErro(corpo)) {
        const { code, message, canSaveAnyway } = corpo.error;
        return new ErroApi({ codigo: code, mensagem: message, status: resposta.status, podeSalvarMesmoAssim: canSaveAnyway });
    }

    return new ErroApi({
        codigo: "erro_desconhecido",
        mensagem: "Algo deu errado no servidor. Tente novamente em instantes.",
        status: resposta.status,
    });
}

function ehCorpoErro(corpo: unknown): corpo is CorpoErro {
    const erro = (corpo as Partial<CorpoErro> | null)?.error;
    return typeof erro?.code === "string" && typeof erro.message === "string";
}
