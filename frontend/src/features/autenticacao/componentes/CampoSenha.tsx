import type { ReactNode } from "react";
import { Input } from "@/components/base/input/input";

type PropsCampoSenha = {
    valor: string;
    aoMudar: (valor: string) => void;
    autoComplete: "current-password" | "new-password";
    dica?: ReactNode;
    estaInvalido?: boolean;
};

export function CampoSenha({ valor, aoMudar, autoComplete, dica, estaInvalido }: PropsCampoSenha) {
    return (
        <Input
            label="Senha"
            type="password"
            name="password"
            autoComplete={autoComplete}
            value={valor}
            onChange={aoMudar}
            isInvalid={estaInvalido}
            hint={dica}
            hideRequiredIndicator
        />
    );
}
