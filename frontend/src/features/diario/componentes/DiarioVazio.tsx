const PERGUNTAS = ["O que eu fiz ou estudei hoje?", "Onde eu travei?", "O que ficou de dúvida?"];

export function DiarioVazio() {
    return (
        <section className="flex flex-col gap-3 rounded-[26px] border-2 border-dashed border-primary px-7 py-6.5">
            <h2 className="font-display text-cartao font-bold text-primary">Suas notas aparecem aqui</h2>
            <p className="text-md text-tertiary">Para começar, responda a uma destas perguntas. Poucas linhas já ajudam a lembrar do caminho.</p>
            <ul className="list-disc pl-5 text-md text-primary">
                {PERGUNTAS.map((pergunta) => (
                    <li key={pergunta}>{pergunta}</li>
                ))}
            </ul>
        </section>
    );
}
