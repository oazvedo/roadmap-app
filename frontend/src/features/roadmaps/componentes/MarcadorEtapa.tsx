import { cx } from "@/utils/cx";

export type SituacaoEtapa = "falta" | "atual" | "feita";

type PropsMarcadorEtapa = {
    situacao: SituacaoEtapa;
    parte: number;
    girando: boolean;
};

export function MarcadorEtapa({ situacao, parte, girando }: PropsMarcadorEtapa) {
    const feita = situacao === "feita";
    return (
        <svg aria-hidden="true" data-situacao={situacao} viewBox="0 0 22 22" fill="none" className="size-5.5 shrink-0">
            {situacao === "falta" && (
                <circle cx="11" cy="11" r="10" strokeWidth="2" strokeLinecap="round" strokeDasharray="0.1 3.8" className="stroke-current" />
            )}
            {situacao === "atual" && (
                <g strokeWidth="4" className={cx("origin-center", girando && "motion-safe:animate-spin")}>
                    <circle cx="11" cy="11" r="9" className="stroke-ceu" />
                    <circle
                        cx="11"
                        cy="11"
                        r="9"
                        pathLength="1"
                        strokeDasharray="1"
                        strokeDashoffset={1 - parte}
                        transform="rotate(-90 11 11)"
                        className="stroke-(--color-bg-brand-solid) transition-[stroke-dashoffset] duration-[120ms] ease-linear motion-reduce:transition-none"
                    />
                </g>
            )}
            <circle
                cx="11"
                cy="11"
                r="11"
                className={cx(
                    "origin-center fill-(--color-bg-brand-solid) transition-[opacity,scale] duration-[260ms] motion-reduce:transition-none",
                    !feita && "scale-90 opacity-0",
                )}
            />
            <path
                d="M6.6 11.5 9.5 14.3 15 8"
                pathLength="1"
                strokeDasharray="1"
                strokeDashoffset={feita ? 0 : 1}
                strokeWidth="2.4"
                strokeLinecap="round"
                strokeLinejoin="round"
                className={cx("stroke-white transition-[stroke-dashoffset] delay-100 duration-[260ms] motion-reduce:transition-none", !feita && "opacity-0")}
            />
        </svg>
    );
}
