import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { expect, it } from "vitest";
import { servidorMsw } from "../../tests/servidor-msw";

it("mostra a página não encontrada e volta ao início", async () => {
    servidorMsw.use(
        http.get("http://api.teste/auth/me", () => HttpResponse.json({ id: "1", email: "ana@example.com" })),
        http.get("http://api.teste/ai-config", () => HttpResponse.json({ maskedKey: "sk-ant-••••7f3a" })),
        http.get("http://api.teste/health", () => HttpResponse.json({ status: "ok", database: "ok" })),
    );
    window.history.pushState({}, "", "/endereco-inexistente");
    // O roteador lê a URL ao ser criado, por isso o import vem depois do pushState.
    const { App } = await import("./App");

    render(<App />);
    expect(screen.getByRole("heading", { name: "Página não encontrada" })).toBeInTheDocument();

    await userEvent.click(screen.getByRole("link", { name: "Voltar ao início" }));
    expect(await screen.findByRole("heading", { name: "Status do sistema" })).toBeInTheDocument();
});
