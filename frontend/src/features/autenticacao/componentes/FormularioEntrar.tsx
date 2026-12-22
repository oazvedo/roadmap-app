import { type FormEvent, useState } from "react";
import { Link, useLocation, useNavigate } from "react-router";
import type { ErroApi } from "@/compartilhado/api/erro-api";
import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import { Input } from "@/components/base/input/input";
import { useEntrar } from "../hooks/use-entrar";
import { CabecalhoFormulario } from "./CabecalhoFormulario";
import { CampoSenha } from "./CampoSenha";

const MENSAGEM_CAMPOS_VAZIOS = "Informe o e-mail e a senha.";
const MENSAGEM_CREDENCIAIS = "E-mail ou senha incorretos.";
const MENSAGEM_BLOQUEIO = "Muitas tentativas sem sucesso. Por segurança, o login está bloqueado por 15 minutos.";

export function FormularioEntrar() {
    const [email, setEmail] = useState("");
    const [senha, setSenha] = useState("");
    const [erroLocal, setErroLocal] = useState<string | null>(null);
    const entrar = useEntrar();
    const navegar = useNavigate();
    const localizacao = useLocation();

    const estaBloqueado = entrar.error?.codigo === "login_blocked";
    const mensagemErro = erroLocal ?? (entrar.error ? mensagemDoErro(entrar.error) : null);

    function aoMudarEmail(novoEmail: string) {
        setEmail(novoEmail);
        setErroLocal(null);
        entrar.reset();
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();

        if (email.trim() === "" || senha === "") {
            setErroLocal(MENSAGEM_CAMPOS_VAZIOS);
            return;
        }

        setErroLocal(null);
        entrar.mutate({ email: email.trim(), password: senha }, { onSuccess: aoEntrar, onError: aoFalhar });
    }

    function aoEntrar() {
        navegar(rotaDeOrigem(localizacao.state), { replace: true, flushSync: true });
    }

    function aoFalhar() {
        setSenha("");
    }

    return (
        <form noValidate onSubmit={aoEnviar} className="flex flex-col gap-5">
            <CabecalhoFormulario titulo="Entrar" apoio="Roadmap em fases, diário e entrevistas simuladas, com a sua chave de IA." />
            {mensagemErro && <AvisoErro mensagem={mensagemErro} />}
            <Input label="E-mail" type="email" name="email" autoComplete="email" value={email} onChange={aoMudarEmail} hideRequiredIndicator />
            <CampoSenha valor={senha} aoMudar={setSenha} autoComplete="current-password" />
            <Button type="submit" size="lg" isLoading={entrar.isPending} isDisabled={estaBloqueado}>
                Entrar
            </Button>
            <p className="text-center text-md text-primary">
                Ainda não tem conta?{" "}
                <Link to="/criar-conta" className="font-semibold text-brand-700 hover:underline">
                    Criar conta
                </Link>
            </p>
        </form>
    );
}

function mensagemDoErro(erro: ErroApi): string {
    if (erro.codigo === "invalid_credentials") {
        return MENSAGEM_CREDENCIAIS;
    }

    if (erro.codigo === "login_blocked") {
        return MENSAGEM_BLOQUEIO;
    }

    return erro.message;
}

function rotaDeOrigem(estado: unknown): string {
    const origem = (estado as { origem?: { pathname: string; search?: string } } | null)?.origem;
    return origem ? `${origem.pathname}${origem.search ?? ""}` : "/";
}
