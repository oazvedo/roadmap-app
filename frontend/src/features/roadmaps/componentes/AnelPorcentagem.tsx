type PropsAnelPorcentagem = {
    porcentagem: number;
};

export function AnelPorcentagem({ porcentagem }: PropsAnelPorcentagem) {
    return (
        <span className="relative flex size-19 shrink-0 items-center justify-center font-display text-lg font-bold tabular-nums">
            <svg aria-hidden="true" viewBox="0 0 76 76" fill="none" strokeWidth="7" className="absolute inset-0 -rotate-90">
                <circle cx="38" cy="38" r="34" className="stroke-ceu" />
                <circle
                    cx="38"
                    cy="38"
                    r="34"
                    pathLength="1"
                    strokeDasharray="1"
                    strokeDashoffset={1 - porcentagem / 100}
                    className="stroke-(--color-bg-brand-solid) transition-[stroke-dashoffset] duration-[120ms] ease-linear motion-reduce:transition-none"
                />
            </svg>
            {porcentagem}%
        </span>
    );
}
