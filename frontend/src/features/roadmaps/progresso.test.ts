import { describe, expect, it } from "vitest";
import { calcularProgresso } from "./progresso";

const EM_ANDAMENTO = { pronto: false, movimentoReduzido: false };

describe("calcularProgresso", () => {
    it("sobe de 1 em 1, com 7 s por etapa", () => {
        expect(calcularProgresso(350, EM_ANDAMENTO).porcentagem).toBe(1);
        expect(calcularProgresso(3_500, EM_ANDAMENTO)).toMatchObject({ porcentagem: 10, concluidas: 0, parteDaAtual: 0.5 });
        expect(calcularProgresso(7_000, EM_ANDAMENTO)).toMatchObject({ porcentagem: 20, concluidas: 1, parteDaAtual: 0 });
    });

    it("para em 95 enquanto a resposta não chega", () => {
        expect(calcularProgresso(120_000, EM_ANDAMENTO)).toMatchObject({ porcentagem: 95, concluidas: 4, esperandoResposta: true });
    });

    it("vai a 100, com todas as etapas feitas, quando a resposta chega", () => {
        expect(calcularProgresso(2_000, { ...EM_ANDAMENTO, pronto: true })).toMatchObject({ porcentagem: 100, concluidas: 5 });
    });

    it("com movimento reduzido, muda de 20 em 20 e não gira", () => {
        const reduzido = { pronto: false, movimentoReduzido: true };

        expect(calcularProgresso(13_000, reduzido).porcentagem).toBe(20);
        expect(calcularProgresso(120_000, reduzido)).toMatchObject({ porcentagem: 80, esperandoResposta: false });
    });
});
