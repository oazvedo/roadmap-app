import type { Detalhes, PedidoRoadmap } from "./tipos";

const MINIMO_CARGO_ALVO = 3;
const MAXIMO_CARGO = 120;
const MAXIMO_ANOS = 50;
const MAXIMO_HORAS = 60;
const MAXIMO_ITENS_STACK = 20;
const MAXIMO_ITEM_STACK = 120;
const MAXIMO_OBJETIVOS = 2000;
const MENSAGEM_CARGO_LONGO = `Use até ${MAXIMO_CARGO} caracteres.`;

export const DETALHES_VAZIOS: Detalhes = { anos: "", horas: "", prazo: "", stack: "", objetivos: "" };

export type ErrosDetalhes = Partial<Record<keyof Detalhes, string>>;

export function validarCargoAtual(cargo: string): string | undefined {
    if (cargo.trim() === "") {
        return "Escreva o seu cargo de hoje.";
    }
    if (contarCaracteres(cargo) > MAXIMO_CARGO) {
        return MENSAGEM_CARGO_LONGO;
    }
}

export function validarCargoAlvo(cargo: string): string | undefined {
    if (cargo.trim() === "") {
        return "Informe o cargo-alvo.";
    }
    if (contarCaracteres(cargo) < MINIMO_CARGO_ALVO) {
        return `Escreva um cargo com ${MINIMO_CARGO_ALVO} letras ou mais.`;
    }
    if (contarCaracteres(cargo) > MAXIMO_CARGO) {
        return MENSAGEM_CARGO_LONGO;
    }
}

export function validarDetalhes(detalhes: Detalhes, hoje: Date): ErrosDetalhes {
    const erros: ErrosDetalhes = {};
    const stack = separarStack(detalhes.stack);

    if (!ehInteiroEntre(detalhes.anos, 0, MAXIMO_ANOS)) {
        erros.anos = `Use um número de 0 a ${MAXIMO_ANOS}.`;
    }
    if (!ehInteiroEntre(detalhes.horas, 1, MAXIMO_HORAS)) {
        erros.horas = `Use um número de 1 a ${MAXIMO_HORAS}.`;
    }
    if (detalhes.prazo !== "" && detalhes.prazo < primeiroPrazo(hoje)) {
        erros.prazo = "Escolha uma data futura.";
    }
    if (stack.length > MAXIMO_ITENS_STACK || stack.some((item) => contarCaracteres(item) > MAXIMO_ITEM_STACK)) {
        erros.stack = `Use até ${MAXIMO_ITENS_STACK} itens, de até ${MAXIMO_ITEM_STACK} caracteres cada.`;
    }
    if (contarCaracteres(detalhes.objetivos) > MAXIMO_OBJETIVOS) {
        erros.objetivos = "Use até 2.000 caracteres.";
    }
    return erros;
}

/** O prazo precisa ser depois de hoje. */
export function primeiroPrazo(hoje: Date): string {
    return formatarData(new Date(hoje.getFullYear(), hoje.getMonth(), hoje.getDate() + 1));
}

export function montarPedido(cargoAtual: string, cargoAlvo: string, detalhes: Detalhes): PedidoRoadmap {
    const stack = separarStack(detalhes.stack);

    return {
        currentRole: cargoAtual.trim(),
        targetRole: cargoAlvo.trim(),
        experienceYears: detalhes.anos.trim() === "" ? undefined : Number(detalhes.anos),
        weeklyHours: detalhes.horas.trim() === "" ? undefined : Number(detalhes.horas),
        targetDate: detalhes.prazo || undefined,
        currentStack: stack.length > 0 ? stack : undefined,
        goals: detalhes.objetivos.trim() || undefined,
    };
}

function separarStack(texto: string): string[] {
    const itens: string[] = [];
    for (const parte of texto.split(",")) {
        const item = parte.trim();
        if (item !== "") {
            itens.push(item);
        }
    }
    return itens;
}

function ehInteiroEntre(texto: string, minimo: number, maximo: number): boolean {
    const limpo = texto.trim();
    if (limpo === "") {
        return true;
    }
    return /^\d+$/.test(limpo) && Number(limpo) >= minimo && Number(limpo) <= maximo;
}

/** O backend conta caracteres Unicode, não unidades UTF-16. */
function contarCaracteres(texto: string): number {
    return Array.from(texto.trim()).length;
}

/** AAAA-MM-DD no fuso da pessoa, o formato do campo de data. */
function formatarData(data: Date): string {
    const mes = String(data.getMonth() + 1).padStart(2, "0");
    const dia = String(data.getDate()).padStart(2, "0");
    return `${data.getFullYear()}-${mes}-${dia}`;
}
