import { contarAceitas, faseAtual } from "../andamento";
import type { Fase } from "../tipos";

const LARGURA = 620;
const BASE = 150;
const TOPO = 22;
const MARGEM = 12;
const RAIO_MAXIMO = 16;
const RAIO_DO_MARCADOR = 5;

type PropsLinhaDeFases = {
    fases: Fase[];
};

export function LinhaDeFases({ fases }: PropsLinhaDeFases) {
    const total = fases.length;
    const aceitas = contarAceitas(fases);
    const degrauAtual = (faseAtual(fases)?.order ?? total) - 1;
    const { largura, altura } = medirDegrau(total);

    return (
        <svg role="img" aria-label={descrever(total, aceitas)} viewBox={`0 0 ${LARGURA} 172`} className="block h-auto w-full fill-none" strokeLinecap="round">
            <path d={desenharDegraus(total, total)} className="stroke-pontilhado-noite" strokeWidth="10" strokeDasharray="0 31" strokeDashoffset="-31" />
            {aceitas > 0 && <path d={desenharDegraus(total, aceitas)} className="stroke-ceu" strokeWidth="20" strokeLinejoin="round" />}
            <circle
                cx={MARGEM + RAIO_DO_MARCADOR + largura * degrauAtual}
                cy={BASE - altura * degrauAtual}
                r="16.4"
                className="fill-white stroke-noite"
                strokeWidth="6"
            />
        </svg>
    );
}

function descrever(total: number, aceitas: number): string {
    if (aceitas === 0) {
        return `Linha pontilhada em ${total} fases propostas`;
    }
    return `Linha contínua em ${aceitas} de ${total} fases`;
}

function medirDegrau(total: number) {
    return { largura: (LARGURA - 2 * MARGEM) / total, altura: (BASE - TOPO) / Math.max(total - 1, 1) };
}

/** A linha das `ate` primeiras fases, numa escada com o `total` delas. */
function desenharDegraus(total: number, ate: number): string {
    const { largura, altura } = medirDegrau(total);
    const raio = Math.min(RAIO_MAXIMO, altura / 2);
    let caminho = `M${MARGEM} ${BASE}`;

    for (let degrau = 1; degrau < ate; degrau++) {
        const x = MARGEM + largura * degrau;
        const y = BASE - altura * degrau;
        caminho += `H${x - raio}a${raio} ${raio} 0 0 0 ${raio} ${-raio}V${y + raio}a${raio} ${raio} 0 0 1 ${raio} ${-raio}`;
    }
    const folga = ate < total ? raio : 0;
    return `${caminho}H${MARGEM + largura * ate - folga}`;
}
