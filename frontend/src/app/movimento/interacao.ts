export type Interacao = {
    teclado: boolean;
    pelaNavegacao: boolean;
};

// `null` até a pessoa interagir: abrir pelo endereço ou recarregar não anima.
let ultima: Interacao | null = null;

window.addEventListener("pointerdown", (evento) => registrar(evento, false), true);
window.addEventListener("keydown", (evento) => registrar(evento, true), true);

function registrar(evento: Event, teclado: boolean) {
    const alvo = evento.target;
    ultima = { teclado, pelaNavegacao: alvo instanceof Element && alvo.closest("nav, header") !== null };
}

export function ultimaInteracao(): Interacao | null {
    return ultima;
}
