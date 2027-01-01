import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { createMemoryRouter } from "react-router";
import { RouterProvider } from "react-router/dom";
import { beforeEach, describe, expect, it } from "vitest";
import { RegiaoToasts } from "@/compartilhado/toasts/RegiaoToasts";
import { servidorMsw } from "../../../../tests/servidor-msw";
import type { Skill } from "../tipos";
import { PaginaSkills } from "./PaginaSkills";

const API = "http://api.teste";
const FASES = [
    { id: "f1", order: 1, title: "Base", status: "completed" },
    { id: "f2", order: 2, title: "Liderança", status: "accepted" },
];
const SKILLS: Skill[] = [
    { id: "s1", name: "Code review", kind: "hard", category: "Engenharia", status: "in_progress", progress: 75 },
    { id: "s2", name: "Feedback", kind: "soft", category: null, status: "missing", progress: 0 },
];

function pagina<Item>(items: Item[]) {
    return HttpResponse.json({ items, page: 1, pageSize: 20, totalItems: items.length, totalPages: 1 });
}

function comRoadmap() {
    servidorMsw.use(
        http.get(`${API}/roadmaps`, () => pagina([{ id: "r1", status: "active" }])),
        http.get(`${API}/roadmaps/r1`, () => HttpResponse.json({ id: "r1", status: "active", phases: FASES })),
        http.get(`${API}/roadmaps/r1/phases/:fase/skills`, ({ params }) => pagina(params.fase === "f2" ? SKILLS : [])),
        http.get(`${API}/roadmaps/r1/phases/:fase/skills/summary`, () => HttpResponse.json({ total: 2, mastered: 1, percentage: 50 })),
    );
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <RouterProvider router={createMemoryRouter([{ path: "/", element: <PaginaSkills /> }])} />
            <RegiaoToasts />
        </QueryClientProvider>,
    );
}

describe("PaginaSkills", () => {
    beforeEach(comRoadmap);

    it("mostra as skills da fase atual em dois grupos, com o progresso e o resumo", async () => {
        renderizar();

        const tecnicas = await screen.findByRole("region", { name: "Técnicas" });
        const comportamentais = screen.getByRole("region", { name: "Comportamentais" });

        expect(within(tecnicas).getByRole("progressbar", { name: "Progresso de Code review" })).toHaveAttribute("aria-valuenow", "75");
        expect(within(comportamentais).getByRole("heading", { name: "Feedback" })).toBeInTheDocument();
        expect(await screen.findByText("1 de 2 dominadas (50%)")).toBeInTheDocument();
    });

    it("troca de fase", async () => {
        renderizar();

        await userEvent.selectOptions(await screen.findByRole("combobox", { name: "Fase" }), "f1");

        expect(await screen.findByText("Esta fase não tem skills.")).toBeInTheDocument();
    });

    it("muda o status à mão e desfaz pelo toast", async () => {
        const chamadas: unknown[] = [];
        servidorMsw.use(
            http.put(`${API}/skills/s2/status`, async ({ request }) => {
                chamadas.push(await request.json());
                return HttpResponse.json(SKILLS[1]);
            }),
            http.delete(`${API}/skills/s2/status`, () => {
                chamadas.push("desfazer");
                return HttpResponse.json(SKILLS[1]);
            }),
        );
        renderizar();

        await userEvent.selectOptions(await screen.findByRole("combobox", { name: "Status de Feedback" }), "mastered");
        await userEvent.click(await screen.findByRole("button", { name: "Desfazer" }));

        await waitFor(() => expect(chamadas).toEqual([{ status: "mastered" }, "desfazer"]));
    });

    it("avisa quando o status não muda", async () => {
        const erro = { error: { code: "roadmap_closed", message: "O roadmap está arquivado." } };
        servidorMsw.use(http.put(`${API}/skills/s2/status`, () => HttpResponse.json(erro, { status: 409 })));
        renderizar();

        await userEvent.selectOptions(await screen.findByRole("combobox", { name: "Status de Feedback" }), "mastered");

        expect(await screen.findByText("O roadmap está arquivado.")).toBeInTheDocument();
    });

    it("explica os status quando ainda não há roadmap", async () => {
        servidorMsw.use(http.get(`${API}/roadmaps`, () => pagina([])));
        renderizar();

        expect(await screen.findByRole("link", { name: "Criar roadmap" })).toHaveAttribute("href", "/roadmap/novo");
    });
});
