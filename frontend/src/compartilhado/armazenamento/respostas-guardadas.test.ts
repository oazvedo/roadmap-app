import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { apagarTodasAsRespostas, guardarRespostas, lerRespostas } from "./respostas-guardadas";

const DIA = 24 * 60 * 60 * 1000;

describe("respostas guardadas", () => {
    beforeEach(() => {
        localStorage.clear();
        vi.useFakeTimers();
    });
    afterEach(() => {
        vi.useRealTimers();
    });

    it("separa as contas", () => {
        guardarRespostas("ana", { cargo: "Dev" });

        expect(lerRespostas("ana")).toEqual({ cargo: "Dev" });
        expect(lerRespostas("bia")).toBeUndefined();
    });

    it("expira 7 dias depois da última mudança, mesmo que a conversa seja aberta", () => {
        guardarRespostas("ana", { cargo: "Dev" });
        vi.advanceTimersByTime(6 * DIA);
        guardarRespostas("ana", { cargo: "Dev" });
        vi.advanceTimersByTime(DIA);

        expect(lerRespostas("ana")).toBeUndefined();
    });

    it("descarta uma entrada ilegível", () => {
        localStorage.setItem("roadmap:conversa:ana", "{quebrado");

        expect(lerRespostas("ana")).toBeUndefined();
        expect(localStorage.getItem("roadmap:conversa:ana")).toBeNull();
    });

    it("ao sair, apaga as de todas as contas e nada mais", () => {
        guardarRespostas("ana", { cargo: "Dev" });
        localStorage.setItem("outra", "1");
        apagarTodasAsRespostas();

        expect(lerRespostas("ana")).toBeUndefined();
        expect(localStorage.getItem("outra")).toBe("1");
    });
});
