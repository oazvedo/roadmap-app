import { type ReactNode, createContext } from "react";

export type DetalheDaTarefa = (tarefaId: string) => ReactNode;

/** Quem monta a rota diz o que aparece ao abrir uma tarefa: as notas são de outra feature. */
export const ContextoDetalheDaTarefa = createContext<DetalheDaTarefa>(() => null);
