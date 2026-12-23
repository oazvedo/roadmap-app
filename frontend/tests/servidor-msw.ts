import { HttpResponse, http } from "msw";
import { setupServer } from "msw/node";

// O menu conta os bloqueios em toda tela logada.
const SEM_BLOQUEIOS = http.get("http://api.teste/blockers", () => HttpResponse.json({ items: [], page: 1, pageSize: 1, totalItems: 0, totalPages: 0 }));

/** Simula a API nos testes. Cada teste registra as respostas que precisa com `servidorMsw.use`. */
export const servidorMsw = setupServer(SEM_BLOQUEIOS);
