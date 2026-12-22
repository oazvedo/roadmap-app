import { describe, expect, it } from "vitest";
import { editarFase, montarConteudo, novoItem, validarEdicao } from "./edicao";
import type { Fase } from "./tipos";

const FASE: Fase = {
    id: "f1",
    order: 1,
    title: "Fundamentos",
    objective: "Entender o papel.",
    topics: ["Papel"],
    estimatedWeeks: 8,
    status: "accepted",
    updatedAt: "v1",
    tasks: [
        { id: "t1", title: "Ler", type: "reading", isRequired: false, status: "todo" },
        { id: "t2", title: "Praticar", type: "practice", isRequired: true, status: "done" },
    ],
    skills: [
        { id: "s1", name: "Planejar", kind: "hard", category: "process", taskIds: ["t1", "t2"] },
        { id: "s2", name: "Escutar", kind: "soft", category: null, taskIds: [] },
    ],
};

describe("montarConteudo", () => {
    it("mantém o id e as ligações do que ficou, e cria o que é novo (CA-RF04.2)", () => {
        const edicao = editarFase(FASE);
        edicao.tarefas = [novoItem(" Escrever "), edicao.tarefas[1], novoItem("  ")];

        const conteudo = montarConteudo(FASE, edicao);

        expect(conteudo.tasks).toEqual([
            { id: undefined, title: "Escrever", type: "other", isRequired: true },
            { id: "t2", title: "Praticar", type: "practice", isRequired: true },
        ]);
        expect(conteudo.skills).toEqual([
            { id: "s1", name: "Planejar", kind: "hard", category: "process", tasks: [1] },
            { id: "s2", name: "Escutar", kind: "soft", category: null, tasks: [] },
        ]);
    });

    it("envia como nova a tarefa que outra aba removeu", () => {
        const conteudo = montarConteudo({ ...FASE, tasks: [FASE.tasks[1]] }, editarFase(FASE));

        expect(conteudo.tasks.map((tarefa) => tarefa.id)).toEqual([undefined, "t2"]);
    });
});

describe("validarEdicao", () => {
    it("aceita a fase como veio, e sem duração", () => {
        expect(validarEdicao(editarFase(FASE))).toEqual({});
        expect(validarEdicao({ ...editarFase(FASE), semanas: "", softSkills: [] })).toEqual({});
    });

    it("aponta cada campo que falta", () => {
        const vazia = { titulo: " ", objetivo: "", semanas: "53", tarefas: [novoItem(" ")], topicos: [], skills: [], softSkills: [] };

        expect(Object.keys(validarEdicao(vazia))).toEqual(["titulo", "objetivo", "semanas", "tarefas", "topicos", "skills"]);
    });

    it("recusa nomes repetidos e mais de 12 skills somadas", () => {
        const edicao = editarFase(FASE);
        const sete = Array.from({ length: 7 }, (_, indice) => novoItem(`skill ${indice}`));

        expect(validarEdicao({ ...edicao, softSkills: [novoItem("PLANEJAR")] }).skills).toBe("Há duas skills com o mesmo nome.");
        expect(validarEdicao({ ...edicao, skills: sete, softSkills: sete }).skills).toBe("Use até 12 skills, somando as soft skills.");
    });
});
