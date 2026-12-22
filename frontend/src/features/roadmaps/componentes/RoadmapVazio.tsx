import { CabecalhoPagina } from "@/compartilhado/componentes/CabecalhoPagina";
import { Cartao } from "@/compartilhado/componentes/Cartao";
import { Button } from "@/components/base/buttons/button";

const O_QUE_TEM = [
    { titulo: "Tópicos", texto: "O que estudar em cada fase, na ordem que faz sentido." },
    { titulo: "Skills", texto: "As habilidades técnicas que o cargo pede, ligadas a tarefas." },
    { titulo: "Soft skills", texto: "Comunicação, feedback e o que mais o cargo exige além do código." },
];

export function RoadmapVazio() {
    return (
        <div className="flex flex-col gap-5">
            <CabecalhoPagina titulo="Roadmap" />
            <section className="flex flex-col items-start gap-3 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
                <h2 className="font-display text-cartao font-bold text-primary">Você ainda não tem um roadmap</h2>
                <p className="max-w-[680px] text-md text-tertiary">
                    É o caminho do seu cargo de hoje ao cargo que você quer, dividido em fases. Responda a duas perguntas e a IA propõe um rascunho.
                </p>
                <Button size="md" href="/roadmap/novo">
                    Criar roadmap
                </Button>
            </section>
            <div className="grid gap-5 sm:grid-cols-3">
                {O_QUE_TEM.map((parte) => (
                    <Cartao key={parte.titulo} titulo={parte.titulo}>
                        <p className="text-md text-tertiary">{parte.texto}</p>
                    </Cartao>
                ))}
            </div>
        </div>
    );
}
