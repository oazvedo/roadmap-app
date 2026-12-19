import { clienteHttp } from "@/compartilhado/api/cliente-http";
import type { Usuario } from "../tipos";

export type DadosEntrar = {
    email: string;
    password: string;
};

export type DadosCadastrar = DadosEntrar & {
    acceptPrivacy: boolean;
};

export function buscarUsuarioAtual(): Promise<Usuario> {
    return clienteHttp.get<Usuario>("/auth/me");
}

export function entrar(dados: DadosEntrar): Promise<Usuario> {
    return clienteHttp.post<Usuario>("/auth/login", dados);
}

export function cadastrar(dados: DadosCadastrar): Promise<Usuario> {
    return clienteHttp.post<Usuario>("/auth/signup", dados);
}

export function sair(): Promise<void> {
    return clienteHttp.post("/auth/logout");
}
