import { useCallback, useEffect, useState } from "react";
import { Button } from "@/components/base/buttons/button";
import { guardarConversa, restaurarConversa } from "../conversa-guardada";
import { useGerarRoadmap } from "../hooks/use-gerar-roadmap";
import { useRolarAte } from "../hooks/use-rolar-ate";
import { resumirDuracao } from "../resumo";
import type { Detalhes, Roadmap } from "../tipos";
import { DETALHES_VAZIOS, montarPedido, validarCargoAlvo, validarCargoAtual } from "../validacao";
import { Balao } from "./Balao";
import { CampoResposta } from "./CampoResposta";
import { FalhaGeracao } from "./FalhaGeracao";
import { FormularioDetalhes } from "./FormularioDetalhes";
import { ChaveSalva, ConectarChave, PedidoDaChave } from "./PassoDaChave";
import { ProgressoGeracao } from "./ProgressoGeracao";

type PropsConversaRoadmap = {
    usuarioId: string;
    semChave: boolean;
};

export function ConversaRoadmap({ usuarioId, semChave }: PropsConversaRoadmap) {
    const [guardada] = useState(() => restaurarConversa(usuarioId));
    const [etapa, setEtapa] = useState(guardada.etapa);
    const [cargoAtual, setCargoAtual] = useState(guardada.cargoAtual);
    const [cargoAlvo, setCargoAlvo] = useState(guardada.cargoAlvo);
    const [detalhes, setDetalhes] = useState(guardada.detalhes);
    const geracao = useGerarRoadmap(usuarioId);
    const [progressoEncerrado, setProgressoEncerrado] = useState(false);
    const aoTerminarProgresso = useCallback(() => setProgressoEncerrado(true), []);
    const mostraProgresso = geracao.estaGerando || (geracao.roadmap !== undefined && !progressoEncerrado);
    const respondeuCargoAtual = etapa !== "cargo-atual";
    const respondeuCargoAlvo = respondeuCargoAtual && etapa !== "cargo-alvo";

    useEffect(() => {
        guardarConversa(usuarioId, { etapa, cargoAtual, cargoAlvo, detalhes });
    }, [usuarioId, etapa, cargoAtual, cargoAlvo, detalhes]);

    function aoResponderCargoAtual(resposta: string) {
        setCargoAtual(resposta);
        setEtapa("cargo-alvo");
    }

    function aoResponderCargoAlvo(resposta: string) {
        setCargoAlvo(resposta);
        setEtapa("convite");
    }

    function aoDetalhar() {
        setEtapa("detalhes");
    }

    function aoCriarComDetalhes() {
        gerar(detalhes);
    }

    function aoCriarSemDetalhes() {
        setDetalhes(DETALHES_VAZIOS);
        gerar(DETALHES_VAZIOS);
    }

    function gerar(detalhesDoPedido: Detalhes) {
        if (semChave) {
            setEtapa("pedir-chave");
            return;
        }
        setEtapa("geracao");
        setProgressoEncerrado(false);
        geracao.gerar(montarPedido(cargoAtual, cargoAlvo, detalhesDoPedido));
    }

    function aoCancelar() {
        geracao.cancelar();
        setEtapa("detalhes");
    }

    function aoMudarRespostas() {
        geracao.cancelar();
        setEtapa("cargo-atual");
    }

    if (etapa === "conectar-chave") {
        return <ConectarChave aoSalvar={() => setEtapa("chave-salva")} aoVoltar={() => setEtapa("pedir-chave")} />;
    }

    return (
        <section aria-label="Conversa" className="flex flex-col gap-5 rounded-[26px] bg-primary px-5 py-6.5 sm:px-7">
            <div className="flex flex-col gap-3.5 min-[960px]:min-h-[430px]">
                <Balao autor="ia">Qual é o seu cargo hoje? Pode contar do seu jeito.</Balao>
                {respondeuCargoAtual && <Balao autor="pessoa">{cargoAtual}</Balao>}
                {respondeuCargoAtual && <Balao autor="ia">E qual cargo você quer alcançar?</Balao>}
                {respondeuCargoAlvo && <Balao autor="pessoa">{cargoAlvo}</Balao>}
                {etapa === "convite" && <ConviteDetalhes aoCriar={aoCriarSemDetalhes} aoDetalhar={aoDetalhar} />}
                {etapa === "detalhes" && (
                    <FormularioDetalhes detalhes={detalhes} aoMudar={setDetalhes} aoCriar={aoCriarComDetalhes} aoPular={aoCriarSemDetalhes} />
                )}
                {etapa === "pedir-chave" && <PedidoDaChave aoConectar={() => setEtapa("conectar-chave")} aoMudarRespostas={aoMudarRespostas} />}
                {etapa === "chave-salva" && <ChaveSalva aoMontar={() => gerar(detalhes)} />}
                {mostraProgresso && <ProgressoGeracao pronto={geracao.roadmap !== undefined} aoTerminar={aoTerminarProgresso} aoCancelar={aoCancelar} />}
                {geracao.erro && <FalhaGeracao erro={geracao.erro} aoTentarDeNovo={geracao.tentarDeNovo} aoMudarRespostas={aoMudarRespostas} />}
                {geracao.roadmap && progressoEncerrado && <ResumoDoRascunho roadmap={geracao.roadmap} />}
            </div>
            {etapa === "cargo-atual" && (
                <CampoResposta
                    key="cargo-atual"
                    rotulo="Seu cargo hoje"
                    exemplo="Dev Pleno, 4 anos com Java"
                    valorInicial={cargoAtual}
                    validar={validarCargoAtual}
                    aoResponder={aoResponderCargoAtual}
                />
            )}
            {etapa === "cargo-alvo" && (
                <CampoResposta
                    key="cargo-alvo"
                    rotulo="Cargo que você quer"
                    exemplo="Tech Lead"
                    valorInicial={cargoAlvo}
                    validar={validarCargoAlvo}
                    aoResponder={aoResponderCargoAlvo}
                />
            )}
        </section>
    );
}

type PropsConviteDetalhes = {
    aoCriar: () => void;
    aoDetalhar: () => void;
};

function ConviteDetalhes({ aoCriar, aoDetalhar }: PropsConviteDetalhes) {
    const botoes = useRolarAte<HTMLDivElement>();

    return (
        <Balao autor="ia">
            Quer detalhar? Experiência, horas por semana e prazo deixam as fases mais realistas.
            <div ref={botoes} className="mt-3.5 flex scroll-mb-8 flex-wrap gap-2.5">
                <Button size="md" onClick={aoCriar}>
                    Criar o roadmap agora
                </Button>
                <Button color="secondary" size="md" onClick={aoDetalhar}>
                    Detalhar
                </Button>
            </div>
        </Balao>
    );
}

type PropsResumoDoRascunho = {
    roadmap: Roadmap;
};

function ResumoDoRascunho({ roadmap }: PropsResumoDoRascunho) {
    return (
        <div role="status" className="flex flex-col">
            <Balao autor="ia">
                <strong className="font-semibold">Seu rascunho está pronto:</strong> {resumirDuracao(roadmap)}.
                <div className="mt-3.5">
                    <Button size="md" href={`/roadmap/${roadmap.id}`}>
                        Ver o meu roadmap
                    </Button>
                </div>
            </Balao>
        </div>
    );
}
