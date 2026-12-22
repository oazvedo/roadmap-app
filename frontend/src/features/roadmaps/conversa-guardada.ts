import { guardarRespostas, lerRespostas } from "@/compartilhado/armazenamento/respostas-guardadas";
import type { Detalhes } from "./tipos";
import { DETALHES_VAZIOS } from "./validacao";

export type Etapa = "cargo-atual" | "cargo-alvo" | "convite" | "detalhes" | "pedir-chave" | "conectar-chave" | "chave-salva" | "geracao";

export type Conversa = {
    etapa: Etapa;
    cargoAtual: string;
    cargoAlvo: string;
    detalhes: Detalhes;
};

const ETAPAS_RETOMAVEIS: Etapa[] = ["cargo-atual", "cargo-alvo", "convite", "detalhes"];

const CONVERSA_NOVA: Conversa = { etapa: "cargo-atual", cargoAtual: "", cargoAlvo: "", detalhes: DETALHES_VAZIOS };

export function restaurarConversa(usuarioId: string): Conversa {
    const guardada = lerRespostas(usuarioId);
    return ehConversa(guardada) ? guardada : CONVERSA_NOVA;
}

export function guardarConversa(usuarioId: string, conversa: Conversa) {
    if (conversa.etapa === "cargo-atual" && conversa.cargoAtual === "") {
        return;
    }
    // A geração e o passo da chave não são retomados: a conversa volta para o passo anterior.
    const retomavel = ETAPAS_RETOMAVEIS.includes(conversa.etapa);
    const etapa = retomavel ? conversa.etapa : etapaAntesDeGerar(conversa.detalhes);
    guardarRespostas(usuarioId, { ...conversa, etapa });
}

function etapaAntesDeGerar(detalhes: Detalhes): Etapa {
    const preencheu = Object.values(detalhes).some((valor) => valor !== "");
    return preencheu ? "detalhes" : "convite";
}

function ehConversa(valor: unknown): valor is Conversa {
    const conversa = valor as Partial<Conversa> | null | undefined;
    return (
        ETAPAS_RETOMAVEIS.includes(conversa?.etapa as Etapa) &&
        typeof conversa?.cargoAtual === "string" &&
        typeof conversa.cargoAlvo === "string" &&
        Object.keys(DETALHES_VAZIOS).every((campo) => typeof conversa.detalhes?.[campo as keyof Detalhes] === "string")
    );
}
