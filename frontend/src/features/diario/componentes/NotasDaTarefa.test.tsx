import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { NotasDaTarefa } from "./NotasDaTarefa";

const NOTA = { id: "n1", content: "Fiz a primeira 1:1", noteDate: "2026-03-05", tasks: [], createdAt: "", updatedAt: "" };

function comNotas(items: object[], totalPages = 1) {
    const filtros: (string | null)[] = [];
    servidorMsw.use(
        http.get("http://api.teste/notes", ({ request }) => {
            const busca = new URL(request.url).searchParams;
            filtros.push(busca.get("taskId"));
            return HttpResponse.json({ items, page: Number(busca.get("page")), pageSize: 20, totalItems: items.length, totalPages });
        }),
    );
    return filtros;
}

function renderizar() {
    render(
        <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
            <MemoryRouter>
                <NotasDaTarefa tarefaId="t1" />
            </MemoryRouter>
        </QueryClientProvider>,
    );
}

describe("notas da tarefa (CA-05.2)", () => {
    it("lista só as notas da tarefa, com paginação", async () => {
        const filtros = comNotas([NOTA], 2);
        renderizar();
        expect(await screen.findByText(NOTA.content)).toBeInTheDocument();
        await userEvent.click(screen.getByRole("button", { name: "Próxima" }));

        expect(await screen.findByText("Página 2 de 2")).toBeInTheDocument();
        expect(filtros).toEqual(["t1", "t1"]);
    });

    it("sem notas, leva ao diário", async () => {
        comNotas([]);
        renderizar();

        expect(await screen.findByRole("link", { name: "Escrever no diário" })).toHaveAttribute("href", "/diario");
    });

    it("mostra o erro e tenta de novo", async () => {
        servidorMsw.use(http.get("http://api.teste/notes", () => HttpResponse.json(null, { status: 500 }), { once: true }));
        renderizar();
        await screen.findByText("Não foi possível carregar as notas");
        comNotas([NOTA]);
        await userEvent.click(screen.getByRole("button", { name: "Tentar novamente" }));

        expect(await screen.findByText(NOTA.content)).toBeInTheDocument();
    });
});
