type DadosErroApi = {
    codigo: string;
    mensagem: string;
    status?: number;
    podeSalvarMesmoAssim?: boolean;
};

/** Erro de uma chamada à API. A `message` está em pt-BR e pode ser mostrada na tela. */
export class ErroApi extends Error {
    readonly codigo: string;
    /** Ausente quando a API não respondeu. */
    readonly status?: number;
    readonly podeSalvarMesmoAssim: boolean;

    constructor({ codigo, mensagem, status, podeSalvarMesmoAssim = false }: DadosErroApi) {
        super(mensagem);
        this.name = "ErroApi";
        this.codigo = codigo;
        this.status = status;
        this.podeSalvarMesmoAssim = podeSalvarMesmoAssim;
    }
}
