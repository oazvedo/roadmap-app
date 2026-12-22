import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { MemoryRouter } from "react-router";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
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

function configAtual(config: Response) {
    servidorMsw.use(http.get(URL_CONFIG, () => config));
}

function avisos() {
    return screen.getByRole("region", { name: "Avisos" });
}

async function renderizar() {
    render(
        <QueryClientProvider client={new QueryClient()}>
            <MemoryRouter>
                <PaginaChaveIa />
                <RegiaoToasts />
            </MemoryRouter>
        </QueryClientProvider>,
    );
    await screen.findByRole("button", { name: /Testar e salvar|Trocar chave/ });
}

async function testarESalvar(chave = CHAVE) {
    await userEvent.type(screen.getByLabelText(/^Chave de API/), chave);
    await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));
}

describe("PaginaChaveIa (RF-02)", () => {
    beforeEach(() => configAtual(falha("ai_config_not_found", "Nenhuma chave de IA configurada.")));

    it("salva a chave válida, mostra só a máscara e limpa o campo", async () => {
        const enviados = responder(() => configSalva("valid"));
        await renderizar();

        await testarESalvar();

        expect(await screen.findByRole("status")).toHaveTextContent("Chave validada e salva");
        expect(avisos()).toHaveTextContent("Chave validada e salva");
        expect(screen.getByText("sk-ant-••••7f3a")).toBeInTheDocument();
        expect(screen.queryByLabelText(/^Chave de API/)).not.toBeInTheDocument();
        expect(enviados).toEqual([{ provider: "anthropic", apiKey: CHAVE, saveEvenIfUnverified: false }]);
    });

    it("mostra a chave inválida e não oferece salvar mesmo assim (CA-02.2)", async () => {
        responder(() => falha("invalid_key", "Chave inválida ou sem permissão"));
        await renderizar();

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
        await renderizar();
        await testarESalvar();
        expect(await screen.findByRole("alert")).toHaveTextContent(mensagem);

        await userEvent.click(screen.getByRole("button", { name: "Salvar mesmo assim" }));

        expect(await screen.findByRole("status")).toHaveTextContent("Chave salva sem verificação");
        expect(avisos()).toHaveTextContent("Chave salva sem verificação");
        expect(enviados[1]).toMatchObject({ apiKey: CHAVE, saveEvenIfUnverified: true });
    });

    it("escolhe o provedor pela lista do celular e deixa o modelo recolhido", async () => {
        const enviados = responder(() => configSalva("valid"));
        await renderizar();
        expect(screen.getByLabelText(/^Modelo/)).not.toBeVisible();

        await userEvent.selectOptions(screen.getByRole("combobox", { name: "Provedor" }), "OpenAI (GPT)");
        expect(screen.getByRole("radio", { name: "OpenAI GPT" })).toBeChecked();
        await testarESalvar();

        await screen.findByRole("status");
        expect(enviados).toMatchObject([{ provider: "openai" }]);
    });

    it("pede a URL base e o modelo só no provedor compatível e os envia", async () => {
        const enviados = responder(() => configSalva("valid"));
        await renderizar();
        expect(screen.queryByLabelText(/^URL base/)).not.toBeInTheDocument();
        await userEvent.click(screen.getByRole("radio", { name: /Compatível com OpenAI/ }));

        await testarESalvar();
        expect(screen.getByRole("alert")).toHaveTextContent("Informe a URL base do provedor.");
        await userEvent.type(screen.getByLabelText(/^URL base/), "https://gateway.exemplo.com/v1");
        await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));
        expect(screen.getByRole("alert")).toHaveTextContent("Informe o modelo do provedor.");
        await userEvent.type(screen.getByLabelText(/^Modelo/), "llama-4");
        await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));

        await screen.findByRole("status");
        expect(enviados).toMatchObject([{ provider: "openai_compatible", baseUrl: "https://gateway.exemplo.com/v1" }]);
        expect(enviados).toMatchObject([{ model: "llama-4" }]);
    });

    it("troca a chave com o campo vazio e permite cancelar (CA-02.5)", async () => {
        configAtual(configSalva("valid"));
        await renderizar();

        await userEvent.click(screen.getByRole("button", { name: "Trocar chave" }));
        expect(screen.getByLabelText(/^Chave de API/)).toHaveValue("");
        await userEvent.click(screen.getByRole("button", { name: "Cancelar" }));

        expect(screen.getByText("sk-ant-••••7f3a")).toBeInTheDocument();
    });

    it("descarta o modelo salvo ao trocar de provedor", async () => {
        const salva = { provider: "anthropic", model: "claude-sonnet-5-6", baseUrl: null, maskedKey: "sk-ant-••••7f3a", status: "valid", lastTestedAt: null };
        configAtual(HttpResponse.json(salva));
        const enviados = responder(() => configSalva("valid"));
        await renderizar();
        await userEvent.click(screen.getByRole("button", { name: "Trocar chave" }));
        expect(screen.getByLabelText(/^Modelo/)).toHaveValue("claude-sonnet-5-6");

        await userEvent.click(screen.getByRole("radio", { name: "xAI Grok" }));
        await testarESalvar();

        await screen.findByRole("status");
        expect(enviados).toEqual([{ provider: "xai", apiKey: CHAVE, saveEvenIfUnverified: false }]);
    });

    it("remove a chave e mostra o convite (CA-02.6)", async () => {
        configAtual(configSalva("valid"));
        servidorMsw.use(http.delete(URL_CONFIG, () => new HttpResponse(null, { status: 204 })));
        await renderizar();

        await userEvent.click(screen.getByRole("button", { name: "Remover chave" }));
        expect(screen.getByRole("alert")).toHaveTextContent("Remover esta chave?");
        await userEvent.click(screen.getByRole("button", { name: "Remover" }));

        expect(await screen.findByRole("heading", { name: "Configure sua chave de IA para continuar" })).toBeInTheDocument();
        expect(screen.queryByText("sk-ant-••••7f3a")).not.toBeInTheDocument();
        expect(avisos()).toHaveTextContent("Chave removida");
    });

    it("quando a remoção falha, o aviso fica e permite tentar de novo (CA-17.3)", async () => {
        configAtual(configSalva("valid"));
        servidorMsw.use(http.delete(URL_CONFIG, () => HttpResponse.error()));
        await renderizar();
        await userEvent.click(screen.getByRole("button", { name: "Remover chave" }));
        await userEvent.click(screen.getByRole("button", { name: "Remover" }));

        expect(await within(avisos()).findByRole("alert")).toHaveTextContent("A chave não foi removida");
        servidorMsw.use(http.delete(URL_CONFIG, () => new HttpResponse(null, { status: 204 })));
        await userEvent.click(screen.getByRole("button", { name: "Tentar de novo" }));

        expect(await screen.findByText("Chave removida")).toBeInTheDocument();
    });

    it("não chama a API sem chave", async () => {
        await renderizar();

        await userEvent.click(screen.getByRole("button", { name: "Testar e salvar" }));

        expect(screen.getByRole("alert")).toHaveTextContent("Informe a chave de API.");
    });
});
