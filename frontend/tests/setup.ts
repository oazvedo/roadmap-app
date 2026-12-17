import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterAll, afterEach, beforeAll, vi } from "vitest";
import { servidorMsw } from "./servidor-msw";

// O jsdom não implementa matchMedia, usado pelo ThemeProvider.
vi.stubGlobal("matchMedia", criarMatchMedia);

function criarMatchMedia() {
    return { matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() };
}

beforeAll(() => servidorMsw.listen({ onUnhandledFrame: "error" }));

afterEach(() => {
    cleanup();
    servidorMsw.resetHandlers();
});

afterAll(() => servidorMsw.close());
