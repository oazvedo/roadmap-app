import type { ReactNode } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import { HttpResponse, http } from "msw";
import { expect, it } from "vitest";
import { guardarRespostas, lerRespostas } from "@/compartilhado/armazenamento/respostas-guardadas";
import { servidorMsw } from "../../../../tests/servidor-msw";
import { useSair } from "./use-sair";

it("ao sair, apaga as respostas guardadas no navegador", async () => {
    servidorMsw.use(http.post("http://api.teste/auth/logout", () => new HttpResponse(null, { status: 204 })));
    guardarRespostas("u1", { cargoAtual: "Dev" });
    const queryClient = new QueryClient();
    function Provedor({ children }: { children: ReactNode }) {
        return <QueryClientProvider client={queryClient}>{children}</QueryClientProvider>;
    }
    const { result } = renderHook(() => useSair(), { wrapper: Provedor });

    result.current.mutate();

    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(lerRespostas("u1")).toBeUndefined();
});
