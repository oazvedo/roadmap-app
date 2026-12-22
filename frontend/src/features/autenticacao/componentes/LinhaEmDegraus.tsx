const PONTILHADO_COM_TRECHO =
    "M281.6 470a60 60 0 0 0 60-60V410a60 60 0 0 1 60-60H502.5a60 60 0 0 0 60-60V290a60 60 0 0 1 60-60H679.3a60 60 0 0 0 60-60V170a60 60 0 0 1 60-60H916";
const PONTILHADO_INTEIRO =
    "M100 590H160a60 60 0 0 0 60-60V530a60 60 0 0 1 60-60H310a60 60 0 0 0 60-60V410a60 60 0 0 1 60-60H460a60 60 0 0 0 60-60V290a60 60 0 0 1 60-60H580a60 60 0 0 0 60-60V170a60 60 0 0 1 60-60H760";
const TRECHO_CONTINUO = "M-56 590H60.7a60 60 0 0 0 60-60V530a60 60 0 0 1 60-60H231.2";

type PropsLinhaEmDegraus = {
    jaComecou: boolean;
};

export function LinhaEmDegraus({ jaComecou }: PropsLinhaEmDegraus) {
    const marcador = jaComecou ? { cx: 231.2, cy: 470 } : { cx: 101.2, cy: 590 };

    return (
        <svg role="img" aria-label="Linha que sobe em cinco degraus" viewBox="0 0 860 640" className="block h-auto w-full fill-none" strokeLinecap="round">
            <path
                d={jaComecou ? PONTILHADO_COM_TRECHO : PONTILHADO_INTEIRO}
                className="stroke-pontilhado-noite"
                strokeWidth="32"
                strokeDasharray="0 62"
                strokeDashoffset={jaComecou ? -55.8 : -92}
            />
            {jaComecou && <path d={TRECHO_CONTINUO} className="stroke-ceu" strokeWidth="64" strokeLinejoin="round" />}
            <circle {...marcador} r="52.5" className="fill-white stroke-noite" strokeWidth="19.2" />
        </svg>
    );
}
