import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { dataLocal } from "../datas";
import { PaginaDiario } from "./PaginaDiario";

const API = "http://api.teste";
const NOTA = { id: "n1", content: "Fiz a primeira 1:1", noteDate: "2026-03-05", tasks: [], createdAt: "", updatedAt: "" };

type Envio = { chave: string | null; corpo: unknown };

const TAREFA = { id: "t1", title: "Conduzir 1:1 com o time", type: "practice", isRequired: true, status: "todo" };

function comRoadmap(...tasks: object[]) {
    const fase = { id: "f1", status: "accepted", tasks };
    servidorMsw.use(
        http.get(`${API}/roadmaps`, () => HttpResponse.json({ items: [{ id: "r1", status: "active" }], totalPages: 1 })),
        http.get(`${API}/roadmaps/r1`, () => HttpResponse.json({ id: "r1", status: "active", phases: [fase] })),
    );
}

function comNotas(items: object[], totalPages = 1) {
    comRoadmap();
    servidorMsw.use(
        http.get(`${API}/notes`, ({ request }) => {
            const page = Number(new URL(request.url).searchParams.get("page"));
            return HttpResponse.json({ items, page, pageSize: 20, totalItems: items.length, totalPages });
        }),
    );
}

/** Guarda cada envio e falha nas primeiras `falhas` vezes. */
function receberNotas(falhas = 0) {
    const envios: Envio[] = [];
    servidorMsw.use(
        http.post(`${API}/notes`, async ({ request }) => {
            envios.push({ chave: request.headers.get("Idempotency-Key"), corpo: await request.json() });
            if (envios.length <= falhas) {
                return HttpResponse.json({ error: { code: "internal_error", message: "Falhou aqui." } }, { status: 500 });
            }
            return HttpResponse.json(NOTA, { status: 201 });
        }),
    );
    return envios;
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter([{ path: "/", element: <PaginaDiario /> }])} />
            <RegiaoToasts />
        </QueryClientProvider>,
    );
}

function campoNota() {
    return screen.getByRole("textbox", { name: /^Sua nota/ });
}

async function salvar() {
    await userEvent.click(screen.getByRole("button", { name: "Salvar nota" }));
}

describe("página do diário", () => {
    it("carrega e, sem notas, mostra as perguntas com o formulário aberto", async () => {
        comNotas([]);
        renderizar();

        expect(screen.getByRole("status")).toHaveTextContent("Carregando as notas...");
        expect(await screen.findByText("Onde eu travei?")).toBeInTheDocument();
        expect(screen.getByRole("group", { name: /^Data/ })).toHaveTextContent(new Date().toLocaleDateString("pt-BR"));
    });

    it("mostra o erro e tenta carregar de novo", async () => {
        servidorMsw.use(http.get(`${API}/notes`, () => HttpResponse.json(null, { status: 500 }), { once: true }));
        renderizar();
        await screen.findByText("Não foi possível carregar as notas");
        comNotas([NOTA]);
        await userEvent.click(screen.getByRole("button", { name: "Tentar novamente" }));

        expect(await screen.findByText(NOTA.content)).toBeInTheDocument();
        expect(screen.getByText("5 de março de 2026")).toBeInTheDocument();
    });

    it("troca de página", async () => {
        comNotas([NOTA], 2);
        renderizar();

        expect(await screen.findByRole("button", { name: "Anterior" })).toBeDisabled();
        await userEvent.click(screen.getByRole("button", { name: "Próxima" }));

        expect(await screen.findByText("Página 2 de 2")).toBeInTheDocument();
        expect(screen.getByRole("button", { name: "Próxima" })).toBeDisabled();
    });

    it("não envia nota vazia nem com data no futuro", async () => {
        comNotas([]);
        const envios = receberNotas();
        renderizar();
        await userEvent.type(campoNota(), "   ");
        await userEvent.click(screen.getByRole("spinbutton", { name: /^ano/ }));
        await userEvent.keyboard("2999");
        await salvar();

        expect(screen.getByText("Escreva algo na nota")).toBeInTheDocument();
        expect(screen.getByText("A data não pode ser no futuro")).toBeInTheDocument();
        expect(campoNota()).toHaveFocus();
        expect(envios).toHaveLength(0);
    });

    it("leva o foco para a data quando só ela está errada", async () => {
        comNotas([]);
        renderizar();
        await userEvent.type(campoNota(), "Estudei filas");
        await userEvent.click(screen.getByRole("spinbutton", { name: /^ano/ }));
        await userEvent.keyboard("2999");
        await salvar();

        expect(screen.getByRole("spinbutton", { name: /^dia/ })).toHaveFocus();
    });

    it("salva, avisa e limpa o texto", async () => {
        comNotas([]);
        const envios = receberNotas();
        renderizar();
        await userEvent.type(campoNota(), "  Estudei filas  ");
        await salvar();

        expect(await screen.findByText("Nota salva")).toBeInTheDocument();
        expect(campoNota()).toHaveValue("");
        expect(envios[0].corpo).toEqual({ content: "Estudei filas", noteDate: dataLocal(new Date()), taskIds: [] });
        expect(envios[0].chave).toMatch(/^[0-9a-f-]{36}$/);
    });

    it("na falha mantém o texto e repete a chave só para a mesma nota", async () => {
        comNotas([]);
        const envios = receberNotas(2);
        renderizar();
        await userEvent.type(campoNota(), "Travei no deploy");
        await salvar();
        expect(await screen.findByText("A nota não foi salva")).toBeInTheDocument();
        expect(campoNota()).toHaveValue("Travei no deploy");

        await salvar();
        await waitFor(() => expect(envios).toHaveLength(2));
        expect(envios[1].chave).toBe(envios[0].chave);

        await userEvent.type(campoNota(), " de novo");
        await salvar();
        await waitFor(() => expect(campoNota()).toHaveValue(""));
        expect(envios[2].chave).not.toBe(envios[0].chave);
    });

    it("o Tentar de novo do aviso não apaga o que foi escrito depois", async () => {
        comNotas([]);
        const envios = receberNotas(1);
        renderizar();
        await userEvent.type(campoNota(), "Primeira");
        await salvar();
        await screen.findByText("A nota não foi salva");
        await userEvent.type(campoNota(), " e mais");
        await userEvent.click(screen.getByRole("button", { name: "Tentar de novo" }));

        expect(await screen.findByText("Nota salva")).toBeInTheDocument();
        expect(campoNota()).toHaveValue("Primeira e mais");
        expect(envios[1]).toEqual(envios[0]);
    });

    it("liga a nota a tarefas abertas e concluídas e as mostra nas notas anteriores (CA-05.2)", async () => {
        comNotas([{ ...NOTA, tasks: [{ id: "t9", title: "Ler sobre feedback" }] }]);
        comRoadmap(
            TAREFA,
            { ...TAREFA, id: "t2", title: "Tarefa pronta", status: "done" },
            { ...TAREFA, id: "t3", title: "Tarefa deixada", status: "skipped" },
        );
        const envios = receberNotas();
        renderizar();
        expect(await screen.findByText("Ler sobre feedback")).toBeInTheDocument();
        const caixa = await screen.findByRole("checkbox", { name: TAREFA.title });
        const concluida = screen.getByRole("checkbox", { name: "Tarefa pronta (concluída)" });
        expect(screen.queryByRole("checkbox", { name: /Tarefa deixada/ })).not.toBeInTheDocument();

        await userEvent.type(campoNota(), "Fiz a 1:1");
        await userEvent.click(caixa);
        await userEvent.click(concluida);
        await salvar();

        expect(await screen.findByText("Nota salva")).toBeInTheDocument();
        expect(envios[0].corpo).toMatchObject({ taskIds: ["t1", "t2"] });
        expect(caixa).not.toBeChecked();
    });

    it("deixa salvar sem tarefas quando elas não carregam", async () => {
        comNotas([]);
        servidorMsw.use(http.get(`${API}/roadmaps`, () => HttpResponse.json(null, { status: 500 }), { once: true }));
        renderizar();
        const tentar = await screen.findByRole("button", { name: "Carregar as tarefas" });
        await userEvent.click(tentar);

        expect(await screen.findByText(/Sem tarefas nas fases em andamento/)).toBeInTheDocument();
    });

    it("quando a tarefa não existe mais, atualiza a lista sem oferecer repetir", async () => {
        comNotas([]);
        comRoadmap(TAREFA);
        servidorMsw.use(
            http.post(`${API}/notes`, () => {
                comRoadmap();
                return HttpResponse.json({ error: { code: "task_not_found", message: "Tarefa não encontrada." } }, { status: 404 });
            }),
        );
        renderizar();
        await userEvent.click(await screen.findByRole("checkbox", { name: TAREFA.title }));
        await userEvent.type(campoNota(), "Fiz a 1:1");
        await salvar();

        expect(await screen.findByText("Tarefa não encontrada.")).toBeInTheDocument();
        expect(await screen.findByText(/Sem tarefas nas fases em andamento/)).toBeInTheDocument();
        expect(screen.queryByRole("button", { name: "Tentar de novo" })).not.toBeInTheDocument();
        expect(campoNota()).toHaveValue("Fiz a 1:1");
    });
});
