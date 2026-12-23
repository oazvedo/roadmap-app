export type TarefaLigavel = { id: string; title: string; status?: string };

export function opcoesDeTarefa(oferecidas: TarefaLigavel[], daNota: TarefaLigavel[]): TarefaLigavel[] {
    const opcoes = [...oferecidas];
    for (const tarefa of daNota) {
        if (!opcoes.some((opcao) => opcao.id === tarefa.id)) {
            opcoes.push(tarefa);
        }
    }
    return opcoes;
}

/** Na ordem da lista, e sem o que deixou de ser oferecido. */
export function marcadasNaLista(opcoes: TarefaLigavel[], marcadas: string[]): string[] {
    const ids: string[] = [];
    for (const tarefa of opcoes) {
        if (marcadas.includes(tarefa.id)) {
            ids.push(tarefa.id);
        }
    }
    return ids;
}
