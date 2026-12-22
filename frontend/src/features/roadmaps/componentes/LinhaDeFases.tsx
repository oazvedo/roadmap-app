const LARGURA = 620;
const BASE = 150;
const TOPO = 22;
const MARGEM = 12;
const RAIO_MAXIMO = 16;

type PropsLinhaDeFases = {
    totalDeFases: number;
};

export function LinhaDeFases({ totalDeFases }: PropsLinhaDeFases) {
    return (
        <svg
            role="img"
            aria-label={`Linha pontilhada em ${totalDeFases} fases propostas`}
            viewBox={`0 0 ${LARGURA} 172`}
            className="block h-auto w-full fill-none"
            strokeLinecap="round"
        >
            <path d={desenharDegraus(totalDeFases)} className="stroke-pontilhado-noite" strokeWidth="10" strokeDasharray="0 31" strokeDashoffset="-31" />
            <circle cx={MARGEM + 5} cy={BASE} r="16.4" className="fill-white stroke-noite" strokeWidth="6" />
        </svg>
    );
}

function desenharDegraus(totalDeFases: number): string {
    const largura = (LARGURA - 2 * MARGEM) / totalDeFases;
    const altura = (BASE - TOPO) / Math.max(totalDeFases - 1, 1);
    const raio = Math.min(RAIO_MAXIMO, altura / 2);
    let caminho = `M${MARGEM} ${BASE}`;

    for (let degrau = 1; degrau < totalDeFases; degrau++) {
        const x = MARGEM + largura * degrau;
        const y = BASE - altura * degrau;
        caminho += `H${x - raio}a${raio} ${raio} 0 0 0 ${raio} ${-raio}V${y + raio}a${raio} ${raio} 0 0 1 ${raio} ${-raio}`;
    }
    return `${caminho}H${LARGURA - MARGEM}`;
}
