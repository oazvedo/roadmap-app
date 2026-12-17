import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import path from "path";
import { defineConfig } from "vitest/config";

const COBERTURA_MINIMA = 70;

export default defineConfig({
    plugins: [react(), tailwindcss()],
    // Usa o .env da raiz do repositório. Só variáveis com prefixo VITE_ chegam ao navegador.
    envDir: "..",
    resolve: {
        alias: {
            "@": path.resolve(import.meta.dirname, "./src"),
        },
    },
    server: {
        port: 5173,
        // O backend só aceita a origem de CORS_ALLOWED_ORIGIN; outra porta não funcionaria.
        strictPort: true,
    },
    test: {
        environment: "jsdom",
        setupFiles: "./tests/setup.ts",
        env: { VITE_API_BASE_URL: "http://api.teste" },
        coverage: {
            include: ["src/app/**", "src/compartilhado/**", "src/features/**"],
            exclude: ["src/app/main.tsx"],
            thresholds: { lines: COBERTURA_MINIMA, branches: COBERTURA_MINIMA },
        },
    },
});
