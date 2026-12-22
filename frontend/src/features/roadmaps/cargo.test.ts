import { describe, expect, it } from "vitest";
import { resumirCargo } from "./cargo";

describe("resumirCargo", () => {
    it.each([
        ["Sou dev pleno, 3 anos com c# .net", "Dev pleno"],
        ["Trabalho como analista de suporte há 2 anos", "Analista de suporte"],
        ["dev júnior 2 anos de Java", "Dev júnior"],
        ["Desenvolvedora Pleno (backend)", "Desenvolvedora Pleno"],
        ["Dev Pleno - fintech", "Dev Pleno"],
        ["Quero ser um Tech Lead. Gosto de pessoas.", "Tech Lead"],
        ["Sou estudante", "Estudante"],
    ])("de '%s' fica só o cargo", (texto, cargo) => {
        expect(resumirCargo(texto)).toBe(cargo);
    });

    it.each(["Dev Senior", "Desenvolvedor .NET Pleno", "Engenheiro de dados e IA", "Busco o primeiro emprego", "Tenho 3 anos de Java", "Tech-lead"])(
        "'%s' não muda",
        (texto) => {
            expect(resumirCargo(texto)).toBe(texto);
        },
    );

    it("texto sem cargo reconhecível aparece como veio", () => {
        expect(resumirCargo(" (a definir) ")).toBe("(a definir)");
    });
});
