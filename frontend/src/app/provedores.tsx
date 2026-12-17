import type { ReactNode } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ThemeProvider } from "@/providers/theme-provider";

const TENTATIVAS_EXTRAS = 1;

const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: TENTATIVAS_EXTRAS } },
});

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
