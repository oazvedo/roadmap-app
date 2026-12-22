import { type FC, type PointerEvent, useState } from "react";
import { AlertTriangle, Check, InfoCircle, XClose } from "@untitledui/icons";
import { Link } from "react-router";
import { cx } from "@/utils/cx";
import { type AcaoToast, type DadosToast, type TipoToast, fecharToast } from "./fila-toasts";
import { useFecharSozinho } from "./use-fechar-sozinho";

const ICONES: Record<TipoToast, FC<{ className?: string; "aria-hidden"?: "true" }>> = {
    sucesso: Check,
    info: InfoCircle,
    erro: AlertTriangle,
};

type PropsToast = { toast: DadosToast };

export function Toast({ toast }: PropsToast) {
    const [temMouse, setTemMouse] = useState(false);
    const [temFoco, setTemFoco] = useState(false);
    const ehErro = toast.tipo === "erro";
    const Icone = ICONES[toast.tipo];
    const classesDoBotao = cx(
        "flex min-h-11 shrink-0 cursor-pointer items-center justify-center rounded-full focus-visible:outline-3",
        ehErro ? "outline-focus-ring hover:bg-secondary" : "outline-ceu hover:bg-white/12",
    );
    useFecharSozinho(toast, temMouse || temFoco);

    // No toque não há "sair de cima", e o tempo ficaria parado.
    function aoEntrarPonteiro(evento: PointerEvent) {
        setTemMouse(evento.pointerType === "mouse");
    }

    function aoFechar() {
        fecharToast(toast.id);
    }

    return (
        <div
            role={ehErro ? "alert" : undefined}
            inert={toast.estaSaindo}
            onPointerEnter={aoEntrarPonteiro}
            onPointerLeave={() => setTemMouse(false)}
            onFocus={() => setTemFoco(true)}
            onBlur={() => setTemFoco(false)}
            className={cx(
                "pointer-events-auto flex min-h-15 w-full flex-wrap items-center gap-x-3.5 rounded-3xl py-2 pr-2 pl-5 text-md transition-[translate,opacity] duration-400 min-[900px]:w-[420px] starting:opacity-0 motion-safe:starting:-translate-y-full",
                ehErro ? "border-2 border-error bg-primary text-primary" : "bg-noite text-white",
                toast.estaSaindo && "opacity-0 motion-safe:-translate-y-full",
            )}
        >
            <Icone aria-hidden="true" className={cx("size-5.5 shrink-0", ehErro ? "text-error-primary" : "text-ceu")} />
            <p className="min-w-0 flex-1 basis-[160px] py-1.5 wrap-anywhere">
                <strong className="block font-semibold">{toast.titulo}</strong>
                {toast.detalhe && <span className={ehErro ? "text-tertiary" : "text-texto-noite"}>{toast.detalhe}</span>}
            </p>
            <div className="ml-auto flex">
                {toast.acao && (
                    <Acao
                        acao={toast.acao}
                        aoFechar={aoFechar}
                        className={cx(classesDoBotao, "px-3.5 font-semibold", ehErro ? "text-brand-secondary" : "text-ceu")}
                    />
                )}
                <button type="button" aria-label="Fechar aviso" onClick={aoFechar} className={cx(classesDoBotao, "w-11")}>
                    <XClose aria-hidden="true" className="size-4.5" />
                </button>
            </div>
        </div>
    );
}

type PropsAcao = {
    acao: AcaoToast;
    aoFechar: () => void;
    className: string;
};

function Acao({ acao, aoFechar, className }: PropsAcao) {
    if ("para" in acao) {
        return (
            <Link to={acao.para} onClick={aoFechar} className={className}>
                {acao.texto}
            </Link>
        );
    }

    const { aoAcionar } = acao;

    function aoClicar() {
        aoFechar();
        aoAcionar();
    }

    return (
        <button type="button" onClick={aoClicar} className={className}>
            {acao.texto}
        </button>
    );
}
