import { FormularioChaveIa } from "../componentes/FormularioChaveIa";

export function PaginaChaveIa() {
    return (
        <section className="flex flex-col gap-6">
            <header className="flex flex-col gap-1.5">
                <span className="font-mono text-sm text-brand-700">// configuração</span>
                <h1 className="font-display text-display-xs font-semibold text-primary">Chave de IA</h1>
                <p className="text-md text-tertiary">
                    O app usa a sua própria chave para as funções de IA. O custo das chamadas fica na sua conta do provedor.
                </p>
            </header>
            <FormularioChaveIa />
            <aside className="flex flex-col gap-3 rounded-2xl border border-secondary p-6">
                <h2 className="font-display text-lg font-semibold text-primary">Como a sua chave é protegida</h2>
                <ul className="list-disc space-y-2 pl-5 text-sm text-tertiary">
                    <li>Criptografada antes de ir para o banco (AES-256-GCM).</li>
                    <li>Mostrada só mascarada, com os 4 últimos caracteres.</li>
                    <li>Nunca aparece em logs nem em mensagens de erro.</li>
                </ul>
            </aside>
        </section>
    );
}
