import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { Link, createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaDiario } from "./PaginaDiario";

const API = "http://api.teste";
const NOTA = { id: "n1", content: "Fiz a primeira 1:1", noteDate: "2026-03-05", tasks: [], createdAt: "", updatedAt: "" };

function abrirDiario() {
    servidorMsw.use(
        http.get(`${API}/roadmaps`, () => HttpResponse.json({ items: [], totalPages: 0 })),
        http.get(`${API}/notes`, () => HttpResponse.json({ items: [NOTA], page: 1, pageSize: 20, totalItems: 1, totalPages: 1 })),
    );
    const diario = (
        <>
            <Link to="/roadmap">Roadmap</Link>
            <PaginaDiario />
        </>
    );
    const rotas = [
        { path: "/diario", element: diario },
        { path: "/roadmap", element: <h1>Outra tela</h1> },
    ];
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter(rotas, { initialEntries: ["/diario"] })} />
            <RegiaoToasts />
        </QueryClientProvider>,
    );
}

async function escrever(texto: string) {
    await userEvent.type(screen.getByRole("textbox", { name: /^Sua nota/ }), texto);
}

async function sairPeloLink() {
    await userEvent.click(screen.getByRole("link", { name: "Roadmap" }));
}

function escolher(nome: string) {
    return userEvent.click(within(screen.getByRole("alertdialog")).getByRole("button", { name: nome }));
}

function avisoDoNavegador(): boolean {
    return !window.dispatchEvent(new Event("beforeunload", { cancelable: true }));
}

describe("aviso de nota não salva", () => {
    it("sem texto escrito, sai direto (CA-05.5)", async () => {
        abrirDiario();
        await escrever("   ");
        expect(avisoDoNavegador()).toBe(false);
        await sairPeloLink();

        expect(screen.getByRole("heading", { name: "Outra tela" })).toBeInTheDocument();
    });

    it("com texto, pede confirmação e deixa continuar ou sair", async () => {
        abrirDiario();
        await escrever("Travei no deploy");
        expect(avisoDoNavegador()).toBe(true);
        await sairPeloLink();
        expect(screen.getByRole("alertdialog", { name: "Sua nota não foi salva" })).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Continuar escrevendo" })).toHaveFocus();
        await userEvent.keyboard("{Escape}");

        await waitFor(() => expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument());
        await waitFor(() => expect(screen.getByRole("link", { name: "Roadmap" })).toHaveFocus());
        expect(screen.getByRole("textbox", { name: /^Sua nota/ })).toHaveValue("Travei no deploy");
        await sairPeloLink();
        await escolher("Sair sem salvar");
        expect(await screen.findByRole("heading", { name: "Outra tela" })).toBeInTheDocument();
    });

    it("Salvar e sair só sai depois de salvar (CA-05.6)", async () => {
        servidorMsw.use(
            http.post(`${API}/notes`, () => HttpResponse.json(null, { status: 500 }), { once: true }),
            http.post(`${API}/notes`, () => HttpResponse.json(NOTA, { status: 201 })),
        );
        abrirDiario();
        await escrever("Travei no deploy");
        await sairPeloLink();
        await escolher("Salvar e sair");
        expect(await screen.findByText("A nota não foi salva")).toBeInTheDocument();
        expect(screen.getByRole("textbox", { name: /^Sua nota/ })).toHaveValue("Travei no deploy");
        expect(screen.queryByRole("heading", { name: "Outra tela" })).not.toBeInTheDocument();

        await waitFor(() => expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument());
        await sairPeloLink();
        await escolher("Salvar e sair");
        expect(await screen.findByRole("heading", { name: "Outra tela" })).toBeInTheDocument();
    });

    it("vale para a edição, e Salvar e sair grava a mudança", async () => {
        const envios: unknown[] = [];
        servidorMsw.use(
            http.put(`${API}/notes/n1`, async ({ request }) => {
                envios.push(await request.json());
                return HttpResponse.json(NOTA);
            }),
        );
        abrirDiario();
        await userEvent.click(await screen.findByRole("button", { name: "Editar" }));
        expect(avisoDoNavegador()).toBe(false);
        await userEvent.type(within(screen.getByRole("form", { name: /^Editar nota/ })).getByRole("textbox"), "!");
        await sairPeloLink();
        await escolher("Salvar e sair");

        expect(await screen.findByRole("heading", { name: "Outra tela" })).toBeInTheDocument();
        expect(envios).toEqual([{ content: `${NOTA.content}!`, noteDate: NOTA.noteDate, taskIds: [] }]);
    });
});
