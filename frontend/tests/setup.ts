import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterAll, afterEach, beforeAll } from "vitest";
import { servidorMsw } from "./servidor-msw";

beforeAll(() => servidorMsw.listen({ onUnhandledFrame: "error" }));

afterEach(() => {
    cleanup();
    servidorMsw.resetHandlers();
});

afterAll(() => servidorMsw.close());
