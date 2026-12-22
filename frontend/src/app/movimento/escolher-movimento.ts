import type { Interacao } from "./interacao";

export type Movimento = "troca" | "frente" | "volta" | "entrada" | undefined;

const TELAS_PUBLICAS = ["/entrar", "/criar-conta", "/privacidade"];

// Ordem dos passos de cada fluxo (11 §11): diz de que lado a próxima tela entra.
const PASSOS: [RegExp, number][] = [
    [/^\/entrar$/, 1],
    [/^\/criar-conta$/, 2],
    [/^\/roadmap\/novo$/, 1],
    [/^\/configuracoes\/ia$/, 2],
    [/^\/roadmap(\/(?!novo$)[^/]+)?$/, 3],
];

export function escolherMovimento(de: string, para: string, interacao: Interacao | null): Movimento {
    if (!interacao || interacao.teclado) {
        return undefined;
    }
    if (TELAS_PUBLICAS.includes(de) !== TELAS_PUBLICAS.includes(para)) {
        return "entrada";
    }
    if (interacao.voltar) {
        return "volta";
    }
    const origem = passoDe(de);
    const destino = passoDe(para);
    if (interacao.pelaNavegacao || origem === undefined || destino === undefined || origem === destino) {
        return "troca";
    }
    return destino > origem ? "frente" : "volta";
}

function passoDe(caminho: string): number | undefined {
    return PASSOS.find(([padrao]) => padrao.test(caminho))?.[1];
}
