import js from "@eslint/js";
import prettier from "eslint-config-prettier";
import boundaries from "eslint-plugin-boundaries";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

const MAXIMO_LINHAS_POR_FUNCAO = 150;

// Código gerado pela CLI do Untitled UI: não é editado à mão nem segue o nosso guia.
const PASTAS_GERADAS = ["src/components/**", "src/providers/**", "src/styles/**", "src/utils/**"];

export default tseslint.config(
    { ignores: ["dist", "coverage", ...PASTAS_GERADAS] },
    js.configs.recommended,
    tseslint.configs.recommended,
    reactHooks.configs.flat.recommended,
    {
        files: ["src/**/*.{ts,tsx}", "tests/**/*.ts"],
        rules: {
            // Guia de legibilidade (docs/08 §5)
            "func-style": ["error", "declaration"],
            "no-nested-ternary": "error",
            "max-lines-per-function": ["error", { max: MAXIMO_LINHAS_POR_FUNCAO }],
        },
    },
    {
        // Testes agrupam os casos em callbacks longos de describe().
        files: ["**/*.test.{ts,tsx}"],
        rules: { "max-lines-per-function": "off" },
    },
    {
        // Regras de dependência (docs/08 §3): app → features → compartilhado → Untitled UI
        files: ["src/**/*.{ts,tsx}"],
        plugins: { boundaries },
        settings: {
            "import/resolver": { typescript: { project: "tsconfig.app.json" } },
            "boundaries/elements": [
                { type: "app", pattern: "src/app" },
                { type: "feature", pattern: "src/features/*", capture: ["nome"] },
                { type: "compartilhado", pattern: "src/compartilhado" },
                { type: "untitledui", pattern: ["src/components", "src/providers", "src/styles", "src/utils"] },
            ],
        },
        rules: {
            "boundaries/dependencies": [
                "error",
                {
                    default: "disallow",
                    message: "Import proibido pelas regras de dependência (docs/08 §3). De outra feature, importe só o index.ts.",
                    policies: [
                        {
                            from: { element: { type: "app" } },
                            allow: { to: { element: { types: ["compartilhado", "untitledui"] } } },
                        },
                        {
                            from: { element: { type: "app" } },
                            allow: { to: { element: { type: "feature", fileInternalPath: "paginas/**" } } },
                        },
                        {
                            from: { element: { type: "feature" } },
                            allow: { to: { element: { types: ["compartilhado", "untitledui"] } } },
                        },
                        {
                            from: { element: { types: ["app", "feature"] } },
                            allow: { to: { element: { type: "feature", fileInternalPath: "index.ts" } } },
                        },
                        {
                            from: { element: { type: "compartilhado" } },
                            allow: { to: { element: { type: "untitledui" } } },
                        },
                    ],
                },
            ],
        },
    },
    prettier,
);
