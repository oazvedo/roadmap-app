import { afterEach, describe, expect, it, vi } from "vitest";
import { dataLocal, formatarData } from "./datas";

afterEach(() => {
    vi.unstubAllEnvs();
});

describe("datas do diário", () => {
    it("usa o dia do fuso da pessoa, não o de UTC", () => {
        vi.stubEnv("TZ", "America/Sao_Paulo");

        expect(dataLocal(new Date("2026-03-06T01:30:00Z"))).toBe("2026-03-05");
    });

    it("mostra a data sem voltar um dia", () => {
        vi.stubEnv("TZ", "America/Sao_Paulo");

        expect(formatarData("2026-03-05")).toBe("5 de março de 2026");
    });
});
