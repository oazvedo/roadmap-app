export const ETAPAS = [
    "Pesquisando o que o cargo exige",
    "Mapeando tópicos de estudo",
    "Levantando skills técnicas",
    "Levantando soft skills",
    "Organizando em fases",
];

// A API só responde no fim: o progresso é uma estimativa pelo tempo (ADR-0005), 7 s por etapa.
const DURACAO_DO_PONTO_MS = 350;
const PONTOS_POR_ETAPA = 100 / ETAPAS.length;
const TETO_SEM_RESPOSTA = 95;

export type Progresso = {
    porcentagem: number;
    /** Etapas já concluídas; a atual é a de mesmo índice. */
    concluidas: number;
    parteDaAtual: number;
    esperandoResposta: boolean;
};

type Opcoes = {
    pronto: boolean;
    movimentoReduzido: boolean;
};

export function calcularProgresso(decorridoMs: number, { pronto, movimentoReduzido }: Opcoes): Progresso {
    if (pronto) {
        return { porcentagem: 100, concluidas: ETAPAS.length, parteDaAtual: 0, esperandoResposta: false };
    }
    let porcentagem = Math.min(TETO_SEM_RESPOSTA, Math.floor(decorridoMs / DURACAO_DO_PONTO_MS));
    if (movimentoReduzido) {
        porcentagem = Math.floor(porcentagem / PONTOS_POR_ETAPA) * PONTOS_POR_ETAPA;
    }
    const concluidas = Math.min(ETAPAS.length - 1, Math.floor(porcentagem / PONTOS_POR_ETAPA));
    return {
        porcentagem,
        concluidas,
        parteDaAtual: (porcentagem - concluidas * PONTOS_POR_ETAPA) / PONTOS_POR_ETAPA,
        esperandoResposta: porcentagem === TETO_SEM_RESPOSTA,
    };
}
