export const TAMANHO_MINIMO_SENHA = 10;

const PADRAO_EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export function emailEhValido(email: string): boolean {
    return PADRAO_EMAIL.test(email.trim());
}

export function senhaEhValida(senha: string): boolean {
    return senha.length >= TAMANHO_MINIMO_SENHA;
}
