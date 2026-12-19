type LinhaTerminal = {
    marcador: "✓" | "▸" | "○";
    texto: string;
};

const LINHAS_EXEMPLO: LinhaTerminal[] = [
    { marcador: "✓", texto: "fase 1 · fundamentos de Rust" },
    { marcador: "▸", texto: "fase 2 · APIs com Axum" },
    { marcador: "○", texto: "fase 3 · entrevista técnica" },
];

export function JanelaTerminal() {
    return (
        <div className="w-full max-w-md rounded-xl border border-secondary bg-primary shadow-xs" aria-label="Exemplo de roadmap">
            <div className="flex items-center gap-1.5 border-b border-secondary px-4 py-3">
                <span className="size-2.5 rounded-full bg-quaternary" />
                <span className="size-2.5 rounded-full bg-quaternary" />
                <span className="size-2.5 rounded-full bg-quaternary" />
                <span className="ml-auto rounded-sm bg-secondary px-1.5 py-0.5 font-mono text-xs text-tertiary">exemplo</span>
            </div>
            <ul className="flex flex-col gap-2 px-4 py-4 font-mono text-sm text-secondary">
                {LINHAS_EXEMPLO.map((linha) => (
                    <li key={linha.texto} className="flex gap-3">
                        <span aria-hidden="true" className="text-brand-700">
                            {linha.marcador}
                        </span>
                        {linha.texto}
                    </li>
                ))}
            </ul>
        </div>
    );
}
