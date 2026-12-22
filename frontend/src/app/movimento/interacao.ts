export type Interacao = {
    teclado: boolean;
    pelaNavegacao: boolean;
    /** Num "Voltar" fora do menu: a tela anterior entra pela esquerda. */
    voltar?: boolean;
};

// `null` até a pessoa interagir: abrir pelo endereço ou recarregar não anima.
let ultima: Interacao | null = null;

window.addEventListener("pointerdown", (evento) => registrar(evento, false), true);
window.addEventListener("keydown", (evento) => registrar(evento, true), true);

function registrar(evento: Event, teclado: boolean) {
    const alvo = evento.target;
    // O CSS usa isto para não animar antes da primeira interação nem pelo teclado (11 §11).
    document.documentElement.dataset.interacao = teclado ? "teclado" : "ponteiro";
    const elemento = alvo instanceof Element ? alvo : null;
    ultima = {
        teclado,
        pelaNavegacao: Boolean(elemento?.closest("nav, header")),
        voltar: Boolean(elemento?.closest("[data-voltar]")),
    };
}

export function ultimaInteracao(): Interacao | null {
    return ultima;
}
