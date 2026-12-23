import { formatarData } from "@/compartilhado/utils/datas";
import { Button } from "@/components/base/buttons/button";
import { cx } from "@/utils/cx";
import { useResolverBloqueio } from "../hooks/use-resolver-bloqueio";
import type { Bloqueio, Severidade } from "../tipos";

const NOMES_DA_SEVERIDADE: Record<Severidade, string> = { high: "alta", medium: "média", low: "baixa" };
const NOMES_DA_ORIGEM: Record<Bloqueio["origin"]["type"], string> = { task: "Tarefa", skill: "Skill" };

type PropsCartaoBloqueio = {
    bloqueio: Bloqueio;
};

export function CartaoBloqueio({ bloqueio }: PropsCartaoBloqueio) {
    const { id, severity, status, summary, origin, evidences, suggestions, resolvedAt } = bloqueio;
    const idDoTitulo = `bloqueio-${id}`;

    return (
        <article aria-labelledby={idDoTitulo} className="overflow-hidden rounded-[26px] bg-primary">
            <header className={cx("flex flex-col gap-1 px-7 py-4", severity === "high" ? "bg-ceu text-noite" : "bg-tertiary text-primary")}>
                <p className="text-sm font-semibold">Severidade {NOMES_DA_SEVERIDADE[severity]}</p>
                <h2 id={idDoTitulo} className="font-display text-cartao font-bold wrap-anywhere">
                    {NOMES_DA_ORIGEM[origin.type]}: {origin.name}
                </h2>
            </header>
            <div className="flex flex-col gap-4 px-7 py-5">
                <p className="text-md wrap-anywhere text-primary">{summary}</p>
                {evidences.length > 0 && <Evidencias evidencias={evidences} />}
                {suggestions.length > 0 && <ProximosPassos sugestoes={suggestions} />}
                {resolvedAt && <p className="text-sm text-tertiary">Resolvido em {new Date(resolvedAt).toLocaleDateString("pt-BR")}</p>}
                {status === "open" && <AcoesDoBloqueio id={id} idDoTitulo={idDoTitulo} />}
            </div>
        </article>
    );
}

function Evidencias({ evidencias }: { evidencias: Bloqueio["evidences"] }) {
    return (
        <section className="flex flex-col gap-2">
            <h3 className="text-sm font-semibold text-tertiary">Nas suas notas</h3>
            <ul className="flex flex-col gap-2">
                {evidencias.map((evidencia) => (
                    <li key={evidencia.noteId} className="rounded-2xl bg-secondary px-4 py-3">
                        <time dateTime={evidencia.noteDate} className="text-sm text-tertiary">
                            {formatarData(evidencia.noteDate)}
                        </time>
                        <blockquote className="text-md wrap-anywhere whitespace-pre-wrap text-primary">{evidencia.excerpt}</blockquote>
                    </li>
                ))}
            </ul>
        </section>
    );
}

function ProximosPassos({ sugestoes }: { sugestoes: Bloqueio["suggestions"] }) {
    return (
        <section className="flex flex-col gap-2">
            <h3 className="text-sm font-semibold text-tertiary">O que fazer agora</h3>
            <ul className="list-disc pl-5 text-md wrap-anywhere text-primary">
                {sugestoes.map((sugestao) => (
                    <li key={sugestao.text}>{sugestao.text}</li>
                ))}
            </ul>
        </section>
    );
}

function AcoesDoBloqueio({ id, idDoTitulo }: { id: string; idDoTitulo: string }) {
    const { resolver, estaResolvendo } = useResolverBloqueio();

    return (
        <div className="flex flex-wrap gap-2.5">
            <Button size="md" aria-describedby={idDoTitulo} isLoading={estaResolvendo} showTextWhileLoading onClick={() => resolver(id)}>
                Marcar como resolvido
            </Button>
            <Button color="secondary" size="md" aria-describedby={idDoTitulo} href="/diario">
                Escrever nota
            </Button>
        </div>
    );
}
