import { setupServer } from "msw/node";

/** Simula a API nos testes. Cada teste registra as respostas que precisa com `servidorMsw.use`. */
export const servidorMsw = setupServer();
