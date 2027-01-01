import { Button } from "@/components/base/buttons/button";

const STATUS_EXPLICADOS = [
    { nome: "Faltante", texto: "Você ainda não começou a desenvolver a skill." },
    { nome: "Em andamento", texto: "Você já está praticando, mas ainda falta." },
    { nome: "Dominada", texto: "Você mostrou que sabe fazer." },
];

export function SkillsVazias() {
    return (
        <section className="flex flex-col items-start gap-4 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
            <h2 className="font-display text-cartao font-bold text-primary">Suas skills aparecem aqui</h2>
            <p className="text-md text-tertiary">Cada fase do roadmap traz um checklist, como "Code review" ou "Dar feedback".</p>
            <dl className="flex flex-col gap-2">
                {STATUS_EXPLICADOS.map((status) => (
                    <div key={status.nome}>
                        <dt className="text-md font-semibold text-primary">{status.nome}</dt>
                        <dd className="text-md text-tertiary">{status.texto}</dd>
                    </div>
                ))}
            </dl>
            <Button size="md" href="/roadmap/novo">
                Criar roadmap
            </Button>
        </section>
    );
}
