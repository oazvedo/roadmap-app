import { createContext, useContext, useState } from "react";
import { useLocation, useNavigationType } from "react-router";
import { type Movimento, escolherMovimento } from "./escolher-movimento";
import { ultimaInteracao } from "./interacao";

export const ContextoMovimento = createContext<Movimento>(undefined);

export function useMovimento(): Movimento {
    return useContext(ContextoMovimento);
}

export function useMovimentoDaNavegacao(): Movimento {
    const { pathname } = useLocation();
    const tipo = useNavigationType();
    const [tela, setTela] = useState<{ caminho: string; movimento: Movimento }>({ caminho: pathname, movimento: undefined });

    if (tela.caminho !== pathname) {
        // Voltar pelo navegador não anima: o gesto de voltar já tem a própria animação.
        const movimento = tipo === "POP" ? undefined : escolherMovimento(tela.caminho, pathname, ultimaInteracao());
        setTela({ caminho: pathname, movimento });
    }
    return tela.movimento;
}
