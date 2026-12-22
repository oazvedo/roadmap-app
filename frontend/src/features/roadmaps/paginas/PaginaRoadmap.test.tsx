import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { HttpResponse, http } from "msw";
import { describe, expect, it } from "vitest";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { PaginaRoadmap } from "./PaginaRoadmap";

const API = "http://api.teste";
const FASE = {
    id: "f1",
    order: 1,
    title: "Fundamentos de liderança",
    objective: "Entender o papel.",
    topics: ["Papel do tech lead"],
    estimatedWeeks: 8,
    status: "proposed",
    tasks: [
        { id: "t1", title: "Conduzir uma retro", isRequired: true },
        { id: "t2", title: "Ler um livro", isRequired: false },
    ],
    skills: [
        { id: "s1", name: "Planejamento", kind: "technical" },
        { id: "s2", name: "Dar feedback", kind: "soft" },
    ],
};
const ROADMAP = {
    id: "r1",
    currentRole: "Dev Pleno",
    targetRole: "Tech Lead",
    status: "draft",
    phases: [FASE, { ...FASE, id: "f2", order: 2, title: "Arquitetura", estimatedWeeks: null }],
};

function pagina(items: object[]) {
    return HttpResponse.json({ items, page: 1, pageSize: 1, totalItems: items.length, totalPages: items.length });
}

function renderizar() {
    const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
        <QueryClientProvider client={queryClient}>
            <PaginaRoadmap />
        </QueryClientProvider>,
    );
}

describe("PaginaRoadmap", () => {
    it("mostra as fases em ordem, com tópicos, tarefas e skills separadas por tipo", async () => {
        servidorMsw.use(
            http.get(`${API}/roadmaps`, () => pagina([{ id: "r1" }])),
            http.get(`${API}/roadmaps/r1`, () => HttpResponse.json(ROADMAP)),
        );
        renderizar();

        expect(await screen.findByRole("heading", { level: 1 })).toHaveTextContent("Dev Pleno para Tech Lead");
        expect(screen.getByText("Rascunho com 2 fases em 8 semanas.")).toBeInTheDocument();
        const [primeira, segunda] = screen.getAllByRole("article");
        expect(primeira).toHaveTextContent("Proposta, 8 semanas");
        expect(primeira).toHaveTextContent("Papel do tech lead");
        expect(within(primeira).getByRole("heading", { name: "Skills" }).parentElement).toHaveTextContent(/Planejamento$/);
        expect(within(primeira).getByRole("heading", { name: "Soft skills" }).parentElement).toHaveTextContent(/Dar feedback$/);
        expect(within(primeira).getByText("Ver as 2 tarefas")).toBeInTheDocument();
        expect(within(primeira).getByText("Conduzir uma retro")).toBeInTheDocument();
        expect(segunda).toHaveTextContent("Arquitetura");
        expect(segunda).not.toHaveTextContent("semanas");
    });

    it("sem roadmap, explica o que é e leva à criação", async () => {
        servidorMsw.use(http.get(`${API}/roadmaps`, () => pagina([])));
        renderizar();

        expect(await screen.findByRole("link", { name: "Criar roadmap" })).toHaveAttribute("href", "/roadmap/novo");
        for (const titulo of ["Tópicos", "Skills", "Soft skills"]) {
            expect(screen.getByRole("heading", { name: titulo })).toBeInTheDocument();
        }
    });

    it("numa falha, permite tentar novamente", async () => {
        let tentativas = 0;
        servidorMsw.use(
            http.get(`${API}/roadmaps`, () => {
                tentativas += 1;
                return tentativas === 1 ? HttpResponse.error() : pagina([]);
            }),
        );
        renderizar();
        await userEvent.click(await screen.findByRole("button", { name: "Tentar novamente" }));

        expect(await screen.findByText("Você ainda não tem um roadmap")).toBeInTheDocument();
    });
});
