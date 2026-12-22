import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { Button } from "@/components/base/buttons/button";

export function PaginaNaoEncontrada() {
    return (
        <section className="flex flex-col items-start gap-4">
            <CabecalhoPagina titulo="Página não encontrada" apoio="O endereço que você abriu não existe ou mudou de lugar." />
            <Button href="/" size="md">
                Voltar ao início
            </Button>
        </section>
    );
}
