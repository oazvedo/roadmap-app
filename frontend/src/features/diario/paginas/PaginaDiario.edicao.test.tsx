import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaDiario } from "./PaginaDiario";

const API = "http://api.teste";
const ANTIGA = { id: "t9", title: "Ler sobre feedback" };
const NOTA = { id: "n1", content: "Fiz a primeira 1:1", noteDate: "2026-03-05", tasks: [ANTIGA], createdAt: "", updatedAt: "" };
const TAREFA = { id: "t1", title: "Conduzir 1:1 com o time", status: "todo" };

/** A API de notas em memória. Devolve o que foi enviado. */
function comDiario() {
    let notas = [NOTA];
    const envios: unknown[] = [];
    const fase = { id: "f1", status: "accepted", tasks: [TAREFA] };
    servidorMsw.use(
        http.get(`${API}/roadmaps`, () => HttpResponse.json({ items: [{ id: "r1", status: "active" }], totalPages: 1 })),
        http.get(`${API}/roadmaps/r1`, () => HttpResponse.json({ id: "r1", status: "active", phases: [fase] })),
        http.get(`${API}/notes`, () => HttpResponse.json({ items: notas, page: 1, pageSize: 20, totalItems: notas.length, totalPages: 1 })),
        http.put(`${API}/notes/n1`, async ({ request }) => {
            const corpo = (await request.json()) as { content: string };
            envios.push(corpo);
            notas = [{ ...NOTA, content: corpo.content }];
            return HttpResponse.json(notas[0]);
        }),
        http.delete(`${API}/notes/n1`, () => {
            notas = [];
            return new HttpResponse(null, { status: 204 });
        }),
        http.post(`${API}/notes`, async ({ request }) => {
            envios.push(await request.json());
            notas = [{ ...NOTA, id: "n2" }];
            return HttpResponse.json(notas[0], { status: 201 });
        }),
    );
    return envios;
}

async function abrirEdicao() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter([{ path: "/", element: <PaginaDiario /> }])} />
            <RegiaoToasts />
        </QueryClientProvider>,
    );
    await userEvent.click(await screen.findByRole("button", { name: "Editar" }));
    return within(screen.getByRole("form", { name: "Editar nota de 5 de março de 2026" }));
}

function clicar(nome: string) {
    return userEvent.click(screen.getByRole("button", { name: nome }));
}

describe("editar e excluir notas", () => {
    it("edita no lugar, mantém a tarefa antiga e devolve o foco", async () => {
        const envios = comDiario();
        const edicao = await abrirEdicao();
        expect(edicao.getByRole("textbox", { name: /^Sua nota/ })).toHaveFocus();
        expect(edicao.getByRole("checkbox", { name: ANTIGA.title })).toBeChecked();
        await userEvent.click(await edicao.findByRole("checkbox", { name: TAREFA.title }));
        await userEvent.type(edicao.getByRole("textbox", { name: /^Sua nota/ }), " com o time");
        await clicar("Salvar");

        expect(await screen.findByText("Nota salva")).toBeInTheDocument();
        expect(envios[0]).toEqual({ content: "Fiz a primeira 1:1 com o time", noteDate: NOTA.noteDate, taskIds: ["t1", "t9"] });
        await waitFor(() => expect(screen.getByRole("button", { name: "Editar" })).toHaveFocus());
    });

    it("cancela sem enviar e não salva texto vazio", async () => {
        const envios = comDiario();
        const edicao = await abrirEdicao();
        await userEvent.clear(edicao.getByRole("textbox", { name: /^Sua nota/ }));
        await clicar("Salvar");
        expect(edicao.getByText("Escreva algo na nota")).toBeInTheDocument();
        await clicar("Cancelar");

        expect(screen.getByText(NOTA.content)).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Editar" })).toHaveFocus();
        expect(envios).toHaveLength(0);
    });

    it("na falha mantém o texto e oferece tentar de novo", async () => {
        comDiario();
        servidorMsw.use(http.put(`${API}/notes/n1`, () => HttpResponse.json(null, { status: 500 }), { once: true }));
        const edicao = await abrirEdicao();
        await userEvent.type(edicao.getByRole("textbox", { name: /^Sua nota/ }), "!");
        await clicar("Salvar");
        expect(await screen.findByText("A nota não foi salva")).toBeInTheDocument();
        expect(edicao.getByRole("textbox", { name: /^Sua nota/ })).toHaveValue(`${NOTA.content}!`);
        await clicar("Tentar de novo");

        expect(await screen.findByText("Nota salva")).toBeInTheDocument();
    });

    it("pede confirmação para excluir e desfaz com texto, data e vínculos (CA-17.2)", async () => {
        const envios = comDiario();
        await abrirEdicao();
        await clicar("Excluir");
        expect(screen.getByRole("button", { name: "Cancelar" })).toHaveFocus();
        await clicar("Cancelar");
        expect(screen.getByRole("button", { name: "Excluir" })).toHaveFocus();
        await clicar("Excluir");
        await clicar("Excluir nota");
        expect(await screen.findByText("Nota excluída")).toBeInTheDocument();
        expect(screen.getByText("Onde eu travei?")).toBeInTheDocument();
        await clicar("Desfazer");

        expect(await screen.findByText(NOTA.content)).toBeInTheDocument();
        expect(envios[0]).toEqual({ content: NOTA.content, noteDate: NOTA.noteDate, taskIds: ["t9"] });
    });
});
