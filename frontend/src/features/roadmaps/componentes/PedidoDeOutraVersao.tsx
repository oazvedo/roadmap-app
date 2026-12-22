import { type FormEvent, useId, useRef, useState } from "react";
import { AvisoErro } from "@/compartilhado/componentes/AvisoErro";
import { CampoTextoLongo } from "@/compartilhado/componentes/CampoTextoLongo";
import { Button } from "@/components/base/buttons/button";
import { useRegenerarFase } from "../hooks/use-regenerar-fase";
import type { Fase } from "../tipos";
import { ehErroDaChave } from "./FalhaGeracao";

const MAXIMO_INSTRUCAO = 500;

type PropsPedidoDeOutraVersao = {
    roadmapId: string;
    fase: Fase;
    aoFechar: (devolveFoco: boolean) => void;
};

export function PedidoDeOutraVersao({ roadmapId, fase, aoFechar }: PropsPedidoDeOutraVersao) {
    const id = useId();
    const formulario = useRef<HTMLFormElement>(null);
    const [instrucao, setInstrucao] = useState("");
    const geracao = useRegenerarFase(roadmapId, fase);

    function aoEnviar(evento: FormEvent) {
        evento.preventDefault();
        if (!geracao.estaGerando) {
            geracao.regenerar(instrucao.trim(), aoTerminar);
        }
    }

    // A geração demora: quem já foi para outra parte da tela não perde o lugar.
    function aoTerminar() {
        aoFechar(formulario.current?.contains(document.activeElement) ?? false);
    }

    return (
        <form ref={formulario} aria-labelledby={id} onSubmit={aoEnviar} className="flex flex-col gap-5">
            <header>
                <h2 id={id} className="font-display text-cartao font-bold text-primary">
                    Pedir outra versão da fase {fase.order}
                </h2>
                <p className="text-tertiary">
                    A IA escreve outra fase no lugar de “{fase.title}”. O que você editou nela também é substituído. As outras fases não mudam.
                </p>
            </header>
            <CampoTextoLongo
                autoFocus
                rotulo="O que você quer diferente? (opcional)"
                maxLength={MAXIMO_INSTRUCAO}
                isReadOnly={geracao.estaGerando}
                value={instrucao}
                onChange={setInstrucao}
            />
            <p role="status" className="text-primary empty:hidden">
                {geracao.estaGerando && "Gerando a nova versão. Costuma levar cerca de 30 segundos, mas pode passar de um minuto."}
            </p>
            {geracao.erro && <AvisoErro mensagem={`A fase continua como estava. ${geracao.erro.message}`} />}
            <div className="flex flex-wrap gap-2.5">
                <Button type="submit" size="md" isLoading={geracao.estaGerando}>
                    {geracao.erro ? "Tentar novamente" : "Gerar outra versão"}
                </Button>
                {geracao.erro && ehErroDaChave(geracao.erro) && (
                    <Button color="secondary" size="md" href="/configuracoes/ia">
                        Ver a chave de IA
                    </Button>
                )}
                <Button color="secondary" size="md" onClick={geracao.estaGerando ? geracao.cancelar : () => aoFechar(true)}>
                    {geracao.estaGerando ? "Cancelar a geração" : "Voltar"}
                </Button>
            </div>
        </form>
    );
}
