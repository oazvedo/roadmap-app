import { type FocusEvent, useEffect, useLayoutEffect, useRef, useSyncExternalStore } from "react";
import { Toast } from "./Toast";
import { fecharToastMaisRecente, lerToasts, ouvirToasts } from "./fila-toasts";

export function RegiaoToasts() {
    const toasts = useSyncExternalStore(ouvirToasts, lerToasts);
    const focoAnterior = useRef<HTMLElement>(null);

    useEffect(() => {
        document.addEventListener("keydown", aoTeclar);
        return () => document.removeEventListener("keydown", aoTeclar);
    }, []);

    // Um toast que sai fica inerte e perde o foco: quem usa o teclado volta para onde estava.
    useLayoutEffect(() => {
        if (document.activeElement?.closest("[inert]")) {
            focoAnterior.current?.focus();
        }
    }, [toasts]);

    function aoReceberFoco(evento: FocusEvent) {
        const origem = evento.relatedTarget;
        if (origem instanceof HTMLElement && !evento.currentTarget.contains(origem)) {
            focoAnterior.current = origem;
        }
    }

    return (
        <section
            aria-label="Avisos"
            aria-live="polite"
            onFocus={aoReceberFoco}
            className="pointer-events-none fixed inset-x-4 top-4 z-50 flex flex-col-reverse items-end gap-2.5 min-[900px]:inset-x-7 min-[900px]:top-6"
        >
            {toasts.map((toast) => (
                <Toast key={toast.id} toast={toast} />
            ))}
        </section>
    );
}

function aoTeclar(evento: KeyboardEvent) {
    if (evento.key === "Escape" && !evento.defaultPrevented) {
        fecharToastMaisRecente();
    }
}
