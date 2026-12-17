type DadosErroApi = {
    codigo: string;
    mensagem: string;
    status?: number;
};

/** Erro de uma chamada à API. A `message` está em pt-BR e pode ser mostrada na tela. */
export class ErroApi extends Error {
    readonly codigo: string;
    /** Ausente quando a API não respondeu. */
    readonly status?: number;

    constructor({ codigo, mensagem, status }: DadosErroApi) {
        super(mensagem);
        this.name = "ErroApi";
        this.codigo = codigo;
        this.status = status;
    }
}
