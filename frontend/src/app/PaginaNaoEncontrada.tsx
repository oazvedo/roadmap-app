import { Button } from "@/components/base/buttons/button";

export function PaginaNaoEncontrada() {
    return (
        <section className="flex flex-col items-start gap-4">
            <h1 className="text-display-xs font-semibold text-primary">Página não encontrada</h1>
            <p className="text-md text-tertiary">O endereço que você abriu não existe ou mudou de lugar.</p>
            <Button href="/">Voltar ao início</Button>
        </section>
    );
}
