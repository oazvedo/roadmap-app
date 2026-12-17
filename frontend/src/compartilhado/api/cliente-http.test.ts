import { HttpResponse, http } from "msw";
import { describe, expect, it } from "vitest";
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
