import type { ConteudoFase, Fase, Skill } from "./tipos";

export const MAXIMO_TITULO_FASE = 160;
export const MAXIMO_OBJETIVO_FASE = 2000;
const MAXIMO_SEMANAS = 52;

/** Um item de uma lista em edição. O id existe só nos que já estavam salvos. */
export type ItemEditado = { chave: string; id?: string; texto: string };

export type NomeDaLista = "tarefas" | "topicos" | "skills" | "softSkills";

/** O que está no formulário, como a pessoa digitou. */
export type EdicaoFase = { titulo: string; objetivo: string; semanas: string } & Record<NomeDaLista, ItemEditado[]>;

export type ErrosEdicao = Partial<Record<"titulo" | "objetivo" | "semanas" | "tarefas" | "topicos" | "skills", string>>;

export const LIMITES_DAS_LISTAS: Record<NomeDaLista, { itens: number; caracteres: number }> = {
    tarefas: { itens: 15, caracteres: 200 },
    topicos: { itens: 12, caracteres: 120 },
    skills: { itens: 12, caracteres: 160 },
    softSkills: { itens: 12, caracteres: 160 },
};

export function novoItem(texto = "", id?: string): ItemEditado {
    return { chave: id ?? crypto.randomUUID(), id, texto };
}

export function editarFase(fase: Fase): EdicaoFase {
    return {
        titulo: fase.title,
        objetivo: fase.objective,
        semanas: fase.estimatedWeeks === null ? "" : String(fase.estimatedWeeks),
        tarefas: fase.tasks.map((tarefa) => novoItem(tarefa.title, tarefa.id)),
        topicos: fase.topics.map((topico) => novoItem(topico)),
        skills: itensDasSkills(fase.skills, "hard"),
        softSkills: itensDasSkills(fase.skills, "soft"),
    };
}

export function edicaoEmBranco(): EdicaoFase {
    return { titulo: "", objetivo: "", semanas: "", tarefas: [novoItem()], topicos: [novoItem()], skills: [novoItem()], softSkills: [novoItem()] };
}

function itensDasSkills(skills: Skill[], tipo: Skill["kind"]): ItemEditado[] {
    return skills.filter((skill) => skill.kind === tipo).map((skill) => novoItem(skill.name, skill.id));
}

export function validarEdicao(edicao: EdicaoFase): ErrosEdicao {
    const erros: ErrosEdicao = {};
    const nomesDasSkills = preenchidos([...edicao.skills, ...edicao.softSkills]).map((item) => item.texto.toLowerCase());

    if (edicao.titulo.trim() === "") {
        erros.titulo = "Escreva o título da fase.";
    }
    if (edicao.objetivo.trim() === "") {
        erros.objetivo = "Escreva o objetivo da fase.";
    }
    if (!ehDuracaoValida(edicao.semanas)) {
        erros.semanas = `Use um número de 1 a ${MAXIMO_SEMANAS}.`;
    }
    if (preenchidos(edicao.tarefas).length === 0) {
        erros.tarefas = "Deixe pelo menos 1 tarefa.";
    }
    if (preenchidos(edicao.topicos).length === 0) {
        erros.topicos = "Deixe pelo menos 1 tópico.";
    }
    if (nomesDasSkills.length === 0) {
        erros.skills = "Deixe pelo menos 1 skill ou soft skill.";
    } else if (nomesDasSkills.length > LIMITES_DAS_LISTAS.skills.itens) {
        erros.skills = `Use até ${LIMITES_DAS_LISTAS.skills.itens} skills, somando as soft skills.`;
    } else if (new Set(nomesDasSkills).size < nomesDasSkills.length) {
        erros.skills = "Há duas skills com o mesmo nome.";
    }
    return erros;
}

function ehDuracaoValida(semanas: string): boolean {
    const texto = semanas.trim();
    if (texto === "") {
        return true;
    }
    return /^\d+$/.test(texto) && Number(texto) >= 1 && Number(texto) <= MAXIMO_SEMANAS;
}

/** `fase` é a versão mais recente: um item que outra aba removeu volta como novo. */
export function montarConteudo(fase: Fase, edicao: EdicaoFase): ConteudoFase {
    const tarefas = preenchidos(edicao.tarefas);
    const tasks: ConteudoFase["tasks"] = [];
    for (const { id, texto } of tarefas) {
        const atual = fase.tasks.find((tarefa) => tarefa.id === id);
        tasks.push({ id: atual?.id, title: texto, type: atual?.type ?? "other", isRequired: atual?.isRequired ?? true });
    }

    const posicoes = new Map<string, number>();
    for (const [posicao, tarefa] of tarefas.entries()) {
        if (tarefa.id) {
            posicoes.set(tarefa.id, posicao);
        }
    }
    return {
        title: edicao.titulo.trim(),
        objective: edicao.objetivo.trim(),
        estimatedWeeks: edicao.semanas.trim() === "" ? null : Number(edicao.semanas),
        topics: preenchidos(edicao.topicos).map((item) => item.texto),
        tasks,
        skills: [...montarSkills(fase, edicao.skills, "hard", posicoes), ...montarSkills(fase, edicao.softSkills, "soft", posicoes)],
    };
}

function montarSkills(fase: Fase, itens: ItemEditado[], tipo: Skill["kind"], posicoes: Map<string, number>): ConteudoFase["skills"] {
    const skills: ConteudoFase["skills"] = [];
    for (const { id, texto } of preenchidos(itens)) {
        const atual = fase.skills.find((skill) => skill.id === id);
        const tasks: number[] = [];
        for (const tarefaId of atual?.taskIds ?? []) {
            const posicao = posicoes.get(tarefaId);
            if (posicao !== undefined) {
                tasks.push(posicao);
            }
        }
        skills.push({ id: atual?.id, name: texto, kind: tipo, category: atual?.category ?? null, tasks });
    }
    return skills;
}

/** Uma linha deixada em branco conta como removida. */
function preenchidos(itens: ItemEditado[]): ItemEditado[] {
    const resultado: ItemEditado[] = [];
    for (const item of itens) {
        const texto = item.texto.trim();
        if (texto !== "") {
            resultado.push({ ...item, texto });
        }
    }
    return resultado;
}
