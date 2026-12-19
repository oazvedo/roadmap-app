import type { ReactNode } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ehNaoAutenticado } from "@/features/autenticacao";
import { ThemeProvider } from "@/providers/theme-provider";

const TENTATIVAS_EXTRAS = 1;

const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: repetirConsulta } },
});

function repetirConsulta(tentativas: number, erro: Error): boolean {
    return !ehNaoAutenticado(erro) && tentativas < TENTATIVAS_EXTRAS;
}

type PropsProvedores = {
    children: ReactNode;
};

export function Provedores({ children }: PropsProvedores) {
    return (
        <ThemeProvider>
            <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>
        </ThemeProvider>
    );
}
