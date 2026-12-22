const PREFIXO = "roadmap:conversa:";
const VALIDADE_EM_MS = 7 * 24 * 60 * 60 * 1000;

type Entrada = {
    mudouEm: number;
    respostas: unknown;
};

// O navegador pode negar o localStorage (modo privado, cota): a conversa segue sem guardar.
export function lerRespostas(usuarioId: string): unknown {
    try {
        const entrada = JSON.parse(localStorage.getItem(PREFIXO + usuarioId) ?? "null") as Entrada | null;
        if (entrada && Date.now() - entrada.mudouEm < VALIDADE_EM_MS) {
            return entrada.respostas;
        }
        localStorage.removeItem(PREFIXO + usuarioId);
    } catch {
        apagarRespostas(usuarioId);
    }
    return undefined;
}

export function guardarRespostas(usuarioId: string, respostas: object) {
    // Só abrir a conversa não renova o prazo: a data é a da última mudança.
    if (JSON.stringify(lerRespostas(usuarioId)) === JSON.stringify(respostas)) {
        return;
    }
    try {
        const entrada: Entrada = { mudouEm: Date.now(), respostas };
        localStorage.setItem(PREFIXO + usuarioId, JSON.stringify(entrada));
    } catch {
        return;
    }
}

export function apagarRespostas(usuarioId: string) {
    try {
        localStorage.removeItem(PREFIXO + usuarioId);
    } catch {
        return;
    }
}

export function apagarTodasAsRespostas() {
    try {
        for (const chave of Object.keys(localStorage)) {
            if (chave.startsWith(PREFIXO)) {
                localStorage.removeItem(chave);
            }
        }
    } catch {
        return;
    }
}
