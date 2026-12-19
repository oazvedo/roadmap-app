import { HttpResponse, http } from "msw";
import { describe, expect, it, vi } from "vitest";
import { servidorMsw } from "../../../tests/servidor-msw";
import { clienteHttp } from "./cliente-http";

const URL_EXEMPLO = "http://api.teste/exemplo";

describe("clienteHttp.get", () => {
    it("retorna o corpo quando a resposta é de sucesso", async () => {
        servidorMsw.use(http.get(URL_EXEMPLO, () => HttpResponse.json({ nome: "teste" })));

        await expect(clienteHttp.get("/exemplo")).resolves.toEqual({ nome: "teste" });
    });

    it("converte o corpo de erro padrão em ErroApi", async () => {
        const corpo = { error: { code: "not_found", message: "Não encontrado." } };
        servidorMsw.use(http.get(URL_EXEMPLO, () => HttpResponse.json(corpo, { status: 404 })));

        await expect(clienteHttp.get("/exemplo")).rejects.toMatchObject({
            name: "ErroApi",
            codigo: "not_found",
            message: "Não encontrado.",
            status: 404,
        });
    });

    it("usa uma mensagem genérica quando o corpo do erro não é o padrão", async () => {
        servidorMsw.use(http.get(URL_EXEMPLO, () => new HttpResponse("<html>", { status: 502 })));

        await expect(clienteHttp.get("/exemplo")).rejects.toMatchObject({ codigo: "erro_desconhecido", status: 502 });
    });

    it("informa falta de conexão quando a API não responde", async () => {
        servidorMsw.use(http.get(URL_EXEMPLO, () => HttpResponse.error()));

        await expect(clienteHttp.get("/exemplo")).rejects.toMatchObject({ codigo: "sem_conexao" });
    });
});

describe("clienteHttp.post", () => {
    it("envia o corpo em JSON e devolve a resposta", async () => {
        servidorMsw.use(http.post(URL_EXEMPLO, async ({ request }) => HttpResponse.json({ recebido: await request.json() }, { status: 201 })));

        await expect(clienteHttp.post("/exemplo", { a: 1 })).resolves.toEqual({ recebido: { a: 1 } });
    });

    it("aceita resposta sem conteúdo", async () => {
        servidorMsw.use(http.post(URL_EXEMPLO, () => new HttpResponse(null, { status: 204 })));

        await expect(clienteHttp.post("/exemplo")).resolves.toBeUndefined();
    });

    it("converte o corpo de erro padrão em ErroApi", async () => {
        const corpo = { error: { code: "invalid_credentials", message: "E-mail ou senha incorretos." } };
        servidorMsw.use(http.post(URL_EXEMPLO, () => HttpResponse.json(corpo, { status: 401 })));

        await expect(clienteHttp.post("/exemplo", {})).rejects.toMatchObject({ codigo: "invalid_credentials", status: 401 });
    });

    it("envia os cookies da sessão", async () => {
        const fetchOriginal = globalThis.fetch;
        const espiao = vi.fn(fetchOriginal);
        vi.stubGlobal("fetch", espiao);
        servidorMsw.use(http.post(URL_EXEMPLO, () => new HttpResponse(null, { status: 204 })));

        await clienteHttp.post("/exemplo");

        expect(espiao).toHaveBeenCalledWith(URL_EXEMPLO, expect.objectContaining({ credentials: "include" }));
        vi.unstubAllGlobals();
    });
});
