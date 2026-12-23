import { cx } from "@/utils/cx";
import type { StatusBloqueio } from "../tipos";

const OPCOES: { status: StatusBloqueio; nome: string }[] = [
    { status: "open", nome: "Abertos" },
    { status: "resolved", nome: "Resolvidos" },
];

type PropsFiltroDeBloqueios = {
    status: StatusBloqueio;
    aoMudar: (status: StatusBloqueio) => void;
};

export function FiltroDeBloqueios({ status, aoMudar }: PropsFiltroDeBloqueios) {
    return (
        <div role="group" aria-label="Mostrar bloqueios" className="flex w-full gap-1 self-start rounded-full bg-tertiary p-1 sm:w-auto">
            {OPCOES.map((opcao) => (
                <button
                    key={opcao.status}
                    type="button"
                    aria-pressed={status === opcao.status}
                    onClick={() => aoMudar(opcao.status)}
                    className={cx(
                        "min-h-11 flex-1 cursor-pointer rounded-full px-5 text-md outline-focus-ring focus-visible:outline-3 sm:flex-none",
                        status === opcao.status ? "bg-primary font-semibold text-primary" : "text-secondary",
                    )}
                >
                    {opcao.nome}
                </button>
            ))}
        </div>
    );
}
