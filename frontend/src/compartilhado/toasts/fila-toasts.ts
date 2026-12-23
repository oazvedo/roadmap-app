export type TipoToast = "sucesso" | "info" | "erro";

/** Leva a outra tela (`para`) ou executa algo (`aoAcionar`). */
export type AcaoToast = { texto: string; para: string } | { texto: string; aoAcionar: () => void };

export type NovoToast = {
    tipo: TipoToast;
    titulo: string;
    detalhe?: string;
    acao?: AcaoToast;
};

export type DadosToast = NovoToast & { id: number; estaSaindo: boolean };

export const DURACAO_DA_SAIDA_MS = 400;
const MAXIMO_VISIVEL = 3;

let toasts: DadosToast[] = [];
let proximoId = 1;
const ouvintes = new Set<() => void>();

export function mostrarToast(novo: NovoToast): number {
    const id = proximoId;
    proximoId += 1;
    atualizar([...toasts, { ...novo, id, estaSaindo: false }]);

    const visiveis = toasts.filter(estaVisivel);
    if (visiveis.length > MAXIMO_VISIVEL) {
        const maisAntigoSemErro = visiveis.find((toast) => toast.tipo !== "erro");
        fecharToast((maisAntigoSemErro ?? visiveis[0]).id);
    }
    return id;
}

export function fecharToast(id: number) {
    const toast = toasts.find((item) => item.id === id);
    if (!toast || toast.estaSaindo) {
        return;
    }

    atualizar(toasts.map((item) => (item.id === id ? { ...item, estaSaindo: true } : item)));
    setTimeout(() => atualizar(toasts.filter((item) => item.id !== id)), DURACAO_DA_SAIDA_MS);
}

export function fecharToastMaisRecente() {
    const maisRecente = toasts.findLast(estaVisivel);
    if (maisRecente) {
        fecharToast(maisRecente.id);
    }
}

export function limparToasts() {
    atualizar([]);
}

export function lerToasts(): DadosToast[] {
    return toasts;
}

export function ouvirToasts(ouvinte: () => void) {
    ouvintes.add(ouvinte);
    return () => ouvintes.delete(ouvinte);
}

function atualizar(novos: DadosToast[]) {
    toasts = novos;
    for (const ouvinte of ouvintes) {
        ouvinte();
    }
}

function estaVisivel(toast: DadosToast): boolean {
    return !toast.estaSaindo;
}
