import { type FormEvent, useState } from "react";
import { Link, useNavigate } from "react-router";
import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { Button } from "@/components/base/buttons/button";
import { Checkbox } from "@/components/base/checkbox/checkbox";
import { Input } from "@/components/base/input/input";
import { useCadastrar } from "../hooks/use-cadastrar";
import { TAMANHO_MINIMO_SENHA, emailEhValido, senhaEhValida } from "../validacoes";
import { CabecalhoFormulario } from "./CabecalhoFormulario";
import { CampoSenha } from "./CampoSenha";

const MENSAGEM_EMAIL_INVALIDO = "Informe um e-mail válido.";
const MENSAGEM_EMAIL_EM_USO = "Este e-mail já está em uso.";
const MENSAGEM_PRIVACIDADE = "Para criar a conta, aceite a Política de Privacidade.";

export function FormularioCadastro() {
    const [email, setEmail] = useState("");
    const [senha, setSenha] = useState("");
    const [aceitouPrivacidade, setAceitouPrivacidade] = useState(false);
    const [jaTentouEnviar, setJaTentouEnviar] = useState(false);
    const cadastrar = useCadastrar();
    const navegar = useNavigate();

    const erroEmail = descobrirErroEmail();
    const senhaInvalida = jaTentouEnviar && !senhaEhValida(senha);
    const faltaPrivacidade = jaTentouEnviar && !aceitouPrivacidade;
    const erroGeral = cadastrar.error && cadastrar.error.codigo !== "email_in_use" ? cadastrar.error.message : null;

    function descobrirErroEmail(): string | null {
        if (cadastrar.error?.codigo === "email_in_use") {
            return MENSAGEM_EMAIL_EM_USO;
        }

        if (jaTentouEnviar && !emailEhValido(email)) {
            return MENSAGEM_EMAIL_INVALIDO;
        }

        return null;
    }

    function aoMudarEmail(novoEmail: string) {
        setEmail(novoEmail);
        cadastrar.reset();
    }

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        setJaTentouEnviar(true);

        if (!emailEhValido(email) || !senhaEhValida(senha) || !aceitouPrivacidade) {
            return;
        }

        cadastrar.mutate({ email: email.trim(), password: senha, acceptPrivacy: aceitouPrivacidade }, { onSuccess: aoCadastrar });
    }

    function aoCadastrar() {
        // flushSync: navega antes que a rota de visitante veja a sessão e mande para "/".
        navegar("/configuracoes/ia", { replace: true, flushSync: true });
    }

    return (
        <form noValidate onSubmit={aoEnviar} className="flex flex-col gap-5">
            <CabecalhoFormulario titulo="Crie sua conta" apoio="Crie a conta, conecte a sua chave de IA e receba um roadmap em fases para o seu objetivo." />
            {erroGeral && <AvisoErro mensagem={erroGeral} />}
            <Input
                label="E-mail"
                type="email"
                name="email"
                autoComplete="email"
                value={email}
                onChange={aoMudarEmail}
                isInvalid={erroEmail !== null}
                hint={erroEmail ?? undefined}
                hideRequiredIndicator
            />
            <CampoSenha
                valor={senha}
                aoMudar={setSenha}
                autoComplete="new-password"
                estaInvalido={senhaInvalida}
                dica={<DicaSenha senha={senha} estaInvalida={senhaInvalida} />}
            />
            <CampoPrivacidade aceitou={aceitouPrivacidade} aoMudar={setAceitouPrivacidade} estaFaltando={faltaPrivacidade} />
            <Button type="submit" size="lg" isLoading={cadastrar.isPending}>
                Criar conta
            </Button>
            <p className="text-center text-md text-primary">
                Já tem conta?{" "}
                <Link to="/entrar" className="font-semibold text-brand-700 hover:underline">
                    Entrar
                </Link>
            </p>
        </form>
    );
}

type PropsDicaSenha = {
    senha: string;
    estaInvalida: boolean;
};

function DicaSenha({ senha, estaInvalida }: PropsDicaSenha) {
    const texto = `Mínimo de ${TAMANHO_MINIMO_SENHA} caracteres`;

    if (senhaEhValida(senha)) {
        return <span className="font-semibold text-success-primary">✓ {texto}</span>;
    }

    return <span className={estaInvalida ? "text-error-primary" : "text-tertiary"}>{texto}</span>;
}

type PropsCampoPrivacidade = {
    aceitou: boolean;
    aoMudar: (aceitou: boolean) => void;
    estaFaltando: boolean;
};

function CampoPrivacidade({ aceitou, aoMudar, estaFaltando }: PropsCampoPrivacidade) {
    return (
        <div className="flex flex-col gap-1.5">
            <Checkbox
                size="md"
                isSelected={aceitou}
                onChange={aoMudar}
                isInvalid={estaFaltando}
                label={
                    <>
                        Li e aceito a{" "}
                        <Link to="/privacidade" target="_blank" className="font-semibold text-brand-700 hover:underline">
                            Política de Privacidade
                        </Link>
                    </>
                }
            />
            {estaFaltando && <p className="text-md text-error-primary">{MENSAGEM_PRIVACIDADE}</p>}
        </div>
    );
}
