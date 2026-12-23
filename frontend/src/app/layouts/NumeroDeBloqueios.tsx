type PropsNumeroDeBloqueios = {
    total?: number;
};

export function NumeroDeBloqueios({ total }: PropsNumeroDeBloqueios) {
    if (!total) {
        return null;
    }
    return (
        <span className="min-w-6 rounded-full bg-ceu px-1.5 py-0.5 text-center text-sm font-semibold text-noite">
            <span aria-hidden="true">{total}</span>
            <span className="sr-only">{total === 1 ? "1 bloqueio aberto" : `${total} bloqueios abertos`}</span>
        </span>
    );
}
