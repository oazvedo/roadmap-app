import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterAll, afterEach, beforeAll } from "vitest";
import { limparToasts } from "@/compartilhado/toasts/fila-toasts";
import { servidorMsw } from "./servidor-msw";

// O jsdom nao implementa a rolagem.
Element.prototype.scrollIntoView = function () {};
window.scrollTo = function () {};

beforeAll(() => servidorMsw.listen({ onUnhandledFrame: "error" }));

afterEach(() => {
    cleanup();
    limparToasts();
    servidorMsw.resetHandlers();
});

afterAll(() => servidorMsw.close());
