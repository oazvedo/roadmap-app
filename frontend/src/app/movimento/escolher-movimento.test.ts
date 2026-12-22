import { describe, expect, it } from "vitest";
import { escolherMovimento } from "./escolher-movimento";

const PONTEIRO = { teclado: false, pelaNavegacao: false };
const MENU = { teclado: false, pelaNavegacao: true };

describe("escolherMovimento", () => {
    it("não anima antes de qualquer interação nem pelo teclado", () => {
        expect(escolherMovimento("/", "/entrar", null)).toBeUndefined();
        expect(escolherMovimento("/", "/roadmap", { teclado: true, pelaNavegacao: true })).toBeUndefined();
    });

    it("pelo menu, o conteúdo só aparece", () => {
        expect(escolherMovimento("/configuracoes/ia", "/roadmap", MENU)).toBe("troca");
    });

    it("num fluxo, a tela entra pelo lado do passo", () => {
        expect(escolherMovimento("/roadmap/novo", "/roadmap/r1", PONTEIRO)).toBe("frente");
        expect(escolherMovimento("/roadmap", "/roadmap/novo", PONTEIRO)).toBe("volta");
        expect(escolherMovimento("/entrar", "/criar-conta", PONTEIRO)).toBe("frente");
        expect(escolherMovimento("/roadmap", "/roadmap/r1", PONTEIRO)).toBe("troca");
    });

    it('num "Voltar", entra pela esquerda', () => {
        expect(escolherMovimento("/roadmap/novo", "/roadmap", { ...PONTEIRO, voltar: true })).toBe("volta");
    });

    it("entrar no app ou sair dele anima a tela inteira, mesmo pelo menu", () => {
        expect(escolherMovimento("/entrar", "/", PONTEIRO)).toBe("entrada");
        expect(escolherMovimento("/roadmap", "/entrar", MENU)).toBe("entrada");
    });
});
