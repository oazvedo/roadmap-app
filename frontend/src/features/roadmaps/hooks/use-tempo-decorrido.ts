import { useEffect, useState } from "react";

const INTERVALO_MS = 100;

export function useTempoDecorrido(parado: boolean): number {
    const [decorrido, setDecorrido] = useState(0);

    useEffect(() => {
        if (parado) {
            return;
        }
        const inicio = Date.now();
        const relogio = setInterval(() => setDecorrido(Date.now() - inicio), INTERVALO_MS);
        return () => clearInterval(relogio);
    }, [parado]);

    return decorrido;
}
