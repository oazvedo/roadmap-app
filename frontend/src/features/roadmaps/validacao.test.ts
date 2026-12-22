import { describe, expect, it } from "vitest";
import { DETALHES_VAZIOS, montarPedido, validarCargoAlvo, validarCargoAtual, validarDetalhes } from "./validacao";

const HOJE = new Date(2026, 11, 22);

describe("cargos", () => {
    it("exige os dois cargos", () => {
        expect(validarCargoAtual("  ")).toBe("Escreva o seu cargo de hoje.");
        expect(validarCargoAlvo("  ")).toBe("Informe o cargo-alvo.");
    });

    it("aceita os limites e recusa o que passa deles", () => {
        expect(validarCargoAlvo("CT")).toBe("Escreva um cargo com 3 letras ou mais.");
        expect(validarCargoAlvo("CTO")).toBeUndefined();
        expect(validarCargoAtual("a".repeat(120))).toBeUndefined();
        expect(validarCargoAtual("a".repeat(121))).toBe("Use até 120 caracteres.");
    });
});

describe("validarDetalhes", () => {
    it("aceita tudo vazio e os valores nos limites", () => {
        expect(validarDetalhes(DETALHES_VAZIOS, HOJE)).toEqual({});
        expect(validarDetalhes({ ...DETALHES_VAZIOS, anos: "0", horas: "60", prazo: "2026-12-23" }, HOJE)).toEqual({});
    });

    it("aponta cada campo inválido", () => {
        const stack = Array(21).fill("Rust").join(",");
        const detalhes = { anos: "51", horas: "0", prazo: "2026-12-22", stack, objetivos: "a".repeat(2001) };

        expect(Object.keys(validarDetalhes(detalhes, HOJE))).toEqual(["anos", "horas", "prazo", "stack", "objetivos"]);
        expect(validarDetalhes({ ...DETALHES_VAZIOS, anos: "2,5" }, HOJE).anos).toBeDefined();
    });
});

describe("montarPedido", () => {
    it("envia só os cargos quando não há detalhes", () => {
        const pedido = montarPedido(" Dev Pleno ", " Tech Lead ", DETALHES_VAZIOS);

        expect(JSON.parse(JSON.stringify(pedido))).toEqual({ currentRole: "Dev Pleno", targetRole: "Tech Lead" });
    });

    it("converte números e separa a stack por vírgula", () => {
        const pedido = montarPedido("Dev", "Tech Lead", { ...DETALHES_VAZIOS, anos: "0", horas: "6", stack: "Java, , Spring " });

        expect(pedido).toMatchObject({ experienceYears: 0, weeklyHours: 6, currentStack: ["Java", "Spring"] });
    });
});
