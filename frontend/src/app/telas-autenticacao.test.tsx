import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";
import { rotas } from "./rotas";

const API = "http://api.teste";
const USUARIO = { id: "1", email: "ana@example.com" };
const SENHA_VALIDA = "senha-segura-123";

function erroApi(status: number, code: string, message: string) {
    return HttpResponse.json({ error: { code, message } }, { status });
}

function semSessao() {
    return http.get(`${API}/auth/me`, () => erroApi(401, "unauthenticated", "Não autenticado."));
}

function comSessao() {
    return http.get(`${API}/auth/me`, () => HttpResponse.json(USUARIO));
}

function responderSaude() {
    return http.get(`${API}/health`, () => HttpResponse.json({ status: "ok", database: "ok" }));
}

function comChaveDeIa() {
    const config = { provider: "anthropic", model: null, baseUrl: null, maskedKey: "sk-ant-••••7f3a", status: "valid", lastTestedAt: null };
    return http.get(`${API}/ai-config`, () => HttpResponse.json(config));
}

function renderizar(caminho: string) {
    const roteador = createMemoryRouter(rotas, { initialEntries: [caminho] });
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });

    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={roteador} />
        </QueryClientProvider>,
    );
    return roteador;
}

function avisos() {
    return screen.getByRole("region", { name: "Avisos" });
}

async function preencherEntrar(email: string, senha: string) {
    await userEvent.type(screen.getByLabelText(/^E-mail/), email);
    await userEvent.type(screen.getByLabelText(/^Senha/), senha);
    await userEvent.click(screen.getByRole("button", { name: "Entrar" }));
}

describe("Tela de entrar", () => {
    it("pede e-mail e senha quando os campos estão vazios", async () => {
        servidorMsw.use(semSessao());
        renderizar("/entrar");

        await userEvent.click(await screen.findByRole("button", { name: "Entrar" }));

        expect(screen.getByRole("alert")).toHaveTextContent("Informe o e-mail e a senha.");
    });

    it("mostra a mensagem única de credenciais e limpa a senha", async () => {
        servidorMsw.use(
            semSessao(),
            http.post(`${API}/auth/login`, () => erroApi(401, "invalid_credentials", "Credenciais inválidas.")),
        );
        renderizar("/entrar");
        await screen.findByRole("button", { name: "Entrar" });

        await preencherEntrar("ana@example.com", SENHA_VALIDA);

        expect(await screen.findByRole("alert")).toHaveTextContent("E-mail ou senha incorretos.");
        expect(screen.getByLabelText(/^Senha/)).toHaveValue("");
    });

    it("mostra o aviso de bloqueio e desativa o botão", async () => {
        servidorMsw.use(
            semSessao(),
            http.post(`${API}/auth/login`, () => erroApi(429, "login_blocked", "Bloqueado.")),
        );
        renderizar("/entrar");
        await screen.findByRole("button", { name: "Entrar" });

        await preencherEntrar("ana@example.com", SENHA_VALIDA);

        expect(await screen.findByRole("alert")).toHaveTextContent("Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos.");
        expect(screen.getByRole("button", { name: "Entrar" })).toBeDisabled();
    });

    it("volta para a rota que a pessoa tentou abrir depois de entrar (CA-RF01.6)", async () => {
        servidorMsw.use(
            semSessao(),
            responderSaude(),
            comChaveDeIa(),
            http.post(`${API}/auth/login`, () => HttpResponse.json(USUARIO)),
        );
        renderizar("/configuracoes/ia");
        await screen.findByRole("button", { name: "Entrar" });

        servidorMsw.use(comSessao());
        await preencherEntrar("ana@example.com", SENHA_VALIDA);

        expect(await screen.findByRole("heading", { name: "Chave de IA" })).toBeInTheDocument();
        expect(avisos()).toHaveTextContent("Você entrou na sua conta");
    });

    it("leva quem já tem sessão para a página inicial", async () => {
        servidorMsw.use(comSessao(), responderSaude(), comChaveDeIa());
        renderizar("/entrar");

        expect(await screen.findByRole("heading", { name: "Status do sistema" })).toBeInTheDocument();
    });

    it("tem o link para o cadastro", async () => {
        servidorMsw.use(semSessao());
        renderizar("/entrar");

        expect(await screen.findByRole("link", { name: "Criar conta" })).toHaveAttribute("href", "/criar-conta");
    });

    it("mostra e oculta a senha", async () => {
        servidorMsw.use(semSessao());
        renderizar("/entrar");
        await screen.findByRole("button", { name: "Entrar" });

        await userEvent.click(screen.getByRole("button", { name: "Mostrar senha" }));

        expect(screen.getByLabelText(/^Senha/)).toHaveAttribute("type", "text");
        expect(screen.getByRole("button", { name: "Ocultar senha" })).toBeInTheDocument();
    });
});

describe("Tela de cadastro", () => {
    async function abrirCadastro() {
        servidorMsw.use(semSessao(), responderSaude(), comChaveDeIa());
        const roteador = renderizar("/criar-conta");
        await screen.findByRole("button", { name: "Criar conta" });
        return roteador;
    }

    async function preencherCadastro(email: string, senha: string, aceitar: boolean) {
        await userEvent.type(screen.getByLabelText(/^E-mail/), email);
        await userEvent.type(screen.getByLabelText(/^Senha/), senha);
        if (aceitar) {
            await userEvent.click(screen.getByRole("checkbox"));
        }
        await userEvent.click(screen.getByRole("button", { name: "Criar conta" }));
    }

    it("valida e-mail, senha e privacidade ao enviar", async () => {
        await abrirCadastro();

        await preencherCadastro("sem-arroba", "curta", false);

        expect(screen.getByText("Informe um e-mail válido.")).toBeInTheDocument();
        expect(screen.getByText("Mínimo de 10 caracteres")).toHaveClass("text-error-primary");
        expect(screen.getByText("Para criar a conta, aceite a Política de Privacidade.")).toBeInTheDocument();
    });

    it("confirma a dica da senha ao atingir 10 caracteres", async () => {
        await abrirCadastro();
        expect(screen.getByText("Mínimo de 10 caracteres")).toHaveClass("text-tertiary");

        await userEvent.type(screen.getByLabelText(/^Senha/), SENHA_VALIDA);

        expect(screen.getByText("✓ Mínimo de 10 caracteres")).toHaveClass("text-success-primary");
    });

    it("mostra que o e-mail já está em uso", async () => {
        await abrirCadastro();
        servidorMsw.use(http.post(`${API}/auth/signup`, () => erroApi(409, "email_in_use", "E-mail em uso.")));

        await preencherCadastro("ana@example.com", SENHA_VALIDA, true);

        expect(await screen.findByText("Este e-mail já está em uso.")).toBeInTheDocument();
    });

    it("cria a conta enviando o aceite e leva à chave de IA (CA-RF02.7)", async () => {
        await abrirCadastro();
        let corpoRecebido: unknown;
        servidorMsw.use(
            http.post(`${API}/auth/signup`, async ({ request }) => {
                corpoRecebido = await request.json();
                return HttpResponse.json(USUARIO, { status: 201 });
            }),
        );

        servidorMsw.use(comSessao());
        await preencherCadastro("ana@example.com", SENHA_VALIDA, true);

        expect(await screen.findByRole("heading", { name: "Chave de IA" })).toBeInTheDocument();
        expect(avisos()).toHaveTextContent("Conta criada");
        expect(corpoRecebido).toEqual({ email: "ana@example.com", password: SENHA_VALIDA, acceptPrivacy: true });
    });
});

describe("Política de Privacidade", () => {
    it("abre sem sessão", async () => {
        servidorMsw.use(semSessao());
        renderizar("/privacidade");

        expect(await screen.findByRole("heading", { name: "Política de Privacidade" })).toBeInTheDocument();
    });
});

describe("Página inicial sem chave", () => {
    it("convida a configurar a chave no lugar do status (CA-RF02.7)", async () => {
        servidorMsw.use(
            comSessao(),
            http.get(`${API}/ai-config`, () => erroApi(404, "ai_config_not_found", "Nenhuma chave.")),
        );
        renderizar("/");

        await userEvent.click(await screen.findByRole("link", { name: "Configurar chave de IA" }));

        expect(await screen.findByRole("heading", { name: "Chave de IA" })).toBeInTheDocument();
    });
});

describe("Sair", () => {
    it("encerra a sessão e volta para o login", async () => {
        servidorMsw.use(
            comSessao(),
            responderSaude(),
            comChaveDeIa(),
            http.post(`${API}/auth/logout`, () => new HttpResponse(null, { status: 204 })),
        );
        renderizar("/");
        await userEvent.click(await screen.findByRole("link", { name: "Chave de IA" }));
        expect(screen.getByRole("heading", { name: "Chave de IA" })).toBeInTheDocument();
        expect(screen.getByRole("link", { name: "Chave de IA" })).toHaveAttribute("aria-current", "page");

        servidorMsw.use(semSessao());
        await userEvent.click(screen.getByRole("button", { name: "Sair" }));

        expect(await screen.findByRole("heading", { name: "Entrar" })).toBeInTheDocument();
        expect(avisos()).toHaveTextContent("Você saiu da sua conta");
    });
});
