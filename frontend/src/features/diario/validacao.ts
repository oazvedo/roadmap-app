import type { EntradaNota } from "./tipos";

export const MAXIMO_CONTEUDO_NOTA = 5000;

export type ErrosNota = {
    conteudo?: string;
    data?: string;
};

export function validarNota({ content, noteDate }: EntradaNota, hoje: string): ErrosNota {
    const erros: ErrosNota = {};

    if (content === "") {
        erros.conteudo = "Escreva algo na nota";
    }
    if (noteDate === "") {
        erros.data = "Escolha a data da nota";
    } else if (noteDate > hoje) {
        erros.data = "A data não pode ser no futuro";
    }

    return erros;
}
