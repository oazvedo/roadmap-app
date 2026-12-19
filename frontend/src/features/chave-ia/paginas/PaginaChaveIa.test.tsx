import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaChaveIa } from "./PaginaChaveIa";

const URL_CONFIG = "http://api.teste/ai-config";
const CHAVE = "sk-ant-api03-FALSAabcdefghij7f3a";

type Corpo = Record<string, unknown>;

function configSalva(status: "valid" | "unverified") {
    const config = { provider: "anthropic", model: null, baseUrl: null, maskedKey: "sk-ant-••••7f3a", status, lastTestedAt: null };
    return HttpResponse.json(config);
}

function falha(code: string, message: string, canSaveAnyway = false) {
    return HttpResponse.json({ error: { code, message, canSaveAnyway } }, { status: 422 });
}

function responder(resposta: (corpo: Corpo) => Response) {
    const enviados: Corpo[] = [];
    servidorMsw.use(
        http.put(URL_CONFIG, async ({ request }) => {
            const corpo = (await request.json()) as Corpo;
            enviados.push(corpo);
            return resposta(corpo);
        }),
    );
    return enviados;
}

function renderizar() {
    render(
        <QueryClientProvider client={new QueryClient()}>
            <PaginaChaveIa />
        </QueryClientProvider>,
    );
}

async function testarESalvar(chave = CHAVE) {
    await userEvent.type(screen.getByLabelText(/^Chave de API/), chave);
    await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));
}

describe("PaginaChaveIa (RF-02)", () => {
    it("salva a chave válida, mostra só a máscara e limpa o campo", async () => {
        const enviados = responder(() => configSalva("valid"));
        renderizar();

        await testarESalvar();

        expect(await screen.findByRole("status")).toHaveTextContent("Chave validada e salvask-ant-••••7f3a");
        expect(screen.getByLabelText(/^Chave de API/)).toHaveValue("");
        expect(enviados).toEqual([{ provider: "anthropic", apiKey: CHAVE, saveEvenIfUnverified: false }]);
    });

    it("mostra a chave inválida e não oferece salvar mesmo assim (CA-02.2)", async () => {
        responder(() => falha("invalid_key", "Chave inválida ou sem permissão"));
        renderizar();

        await testarESalvar();

        expect(await screen.findByRole("alert")).toHaveTextContent("Chave inválida ou sem permissão");
        expect(screen.queryByRole("button", { name: "Salvar mesmo assim" })).not.toBeInTheDocument();
        expect(screen.getByLabelText(/^Chave de API/)).toHaveValue("");
    });

    it.each([
        ["rate_limited", "Limite de requisições atingido. Tente novamente em instantes"],
        ["quota_exceeded", "Cota ou créditos esgotados no provedor"],
        ["timeout", "O provedor não respondeu a tempo"],
    ])("permite salvar mesmo assim na falha %s (CA-02.3)", async (codigo, mensagem) => {
        const enviados = responder((corpo) => (corpo.saveEvenIfUnverified ? configSalva("unverified") : falha(codigo, mensagem, true)));
        renderizar();
        await testarESalvar();
        expect(await screen.findByRole("alert")).toHaveTextContent(mensagem);

        await userEvent.click(screen.getByRole("button", { name: "Salvar mesmo assim" }));

        expect(await screen.findByRole("status")).toHaveTextContent("Chave salva sem verificação");
        expect(enviados[1]).toMatchObject({ apiKey: CHAVE, saveEvenIfUnverified: true });
    });

    it("pede a URL base só no provedor compatível e a envia", async () => {
        const enviados = responder(() => configSalva("valid"));
        renderizar();
        expect(screen.queryByLabelText(/^URL base/)).not.toBeInTheDocument();
        await userEvent.click(screen.getByRole("radio", { name: /Compatível com OpenAI/ }));

        await testarESalvar();
        expect(screen.getByRole("alert")).toHaveTextContent("Informe a URL base do provedor.");
        await userEvent.type(screen.getByLabelText(/^URL base/), "https://gateway.exemplo.com/v1");
        await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));

        await screen.findByRole("status");
        expect(enviados).toMatchObject([{ provider: "openai_compatible", baseUrl: "https://gateway.exemplo.com/v1" }]);
    });

    it("não chama a API sem chave", async () => {
        renderizar();

        await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));

        expect(screen.getByRole("alert")).toHaveTextContent("Informe a chave de API.");
    });
});
