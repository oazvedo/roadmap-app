import { useState } from "react";
import { getLocalTimeZone, today } from "@internationalized/date";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { CampoData } from "./CampoData";

type PropsExemplo = {
    inicial: string;
    minimo?: string;
    maximo?: string;
    podeLimpar?: boolean;
};

function Exemplo({ inicial, ...props }: PropsExemplo) {
    const [valor, setValor] = useState(inicial);

    return (
        <>
            <CampoData rotulo="Data" valor={valor} aoMudar={setValor} {...props} />
            <output>{valor || "sem data"}</output>
        </>
    );
}

async function abrirCalendario() {
    await userEvent.click(screen.getByRole("button", { name: /Calendário/ }));
}

describe("CampoData", () => {
    it("aceita a data digitada em dia, mês e ano", async () => {
        render(<Exemplo inicial="" />);
        await userEvent.click(screen.getByRole("spinbutton", { name: /^dia/ }));
        await userEvent.keyboard("05032026");

        expect(screen.getByRole("status")).toHaveTextContent("2026-03-05");
    });

    it("abre o calendário em português e fecha ao escolher o dia", async () => {
        render(<Exemplo inicial="2026-03-05" />);
        await abrirCalendario();

        expect(screen.getByRole("grid", { name: /março de 2026/ })).toBeInTheDocument();
        await userEvent.click(screen.getByRole("button", { name: /12 de março de 2026/ }));

        expect(screen.getByRole("status")).toHaveTextContent("2026-03-12");
        expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    });

    it("não deixa escolher um dia depois do máximo", async () => {
        render(<Exemplo inicial="2026-03-05" maximo="2026-03-10" />);
        await abrirCalendario();

        expect(screen.getByRole("button", { name: /11 de março de 2026/ })).toHaveAttribute("aria-disabled", "true");
        expect(screen.queryByRole("button", { name: "Hoje" })).not.toBeInTheDocument();
    });

    it("volta para hoje e limpa quando o campo é opcional", async () => {
        render(<Exemplo inicial="2026-03-05" podeLimpar />);
        await abrirCalendario();
        await userEvent.click(screen.getByRole("button", { name: "Hoje" }));

        expect(screen.getByRole("status")).toHaveTextContent(today(getLocalTimeZone()).toString());
        await abrirCalendario();
        await userEvent.click(screen.getByRole("button", { name: "Limpar" }));

        expect(screen.getByRole("status")).toHaveTextContent("sem data");
    });
});
