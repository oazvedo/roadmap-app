import { DotsHorizontal } from "@untitledui/icons";
import { Button } from "react-aria-components";
import { NavLink, useLocation } from "react-router";
import { cx } from "@/utils/cx";
import { FolhaMais, type PropsFolhaMais } from "./FolhaMais";
import { NumeroDeBloqueios } from "./NumeroDeBloqueios";
import { ITENS_DA_BARRA, ITENS_DE_MAIS } from "./itens-do-menu";

const CLASSES_DA_ABA =
    "flex min-h-14 w-full cursor-pointer flex-col items-center justify-center gap-0.5 rounded-2xl text-sm outline-focus-ring focus-visible:outline-3";

type PropsBarraInferior = Omit<PropsFolhaMais, "gatilho">;

export function BarraInferior(props: PropsBarraInferior) {
    const { pathname } = useLocation();
    const estaEmMais = ITENS_DE_MAIS.some((item) => pathname.startsWith(item.para));
    const mais = (
        <Button aria-current={estaEmMais ? "page" : undefined} className={cx("relative", classesDaAba(estaEmMais))}>
            <Capsula ativa={estaEmMais}>
                <DotsHorizontal aria-hidden="true" className="size-5.5" />
            </Capsula>
            Mais
            <span className="absolute top-0 left-1/2 ml-3">
                <NumeroDeBloqueios total={props.bloqueiosAbertos} />
            </span>
        </Button>
    );

    return (
        <nav
            aria-label="Principal"
            className="fixed inset-x-0 bottom-0 z-40 border-t border-secondary bg-primary px-1.5 pt-1.5 pb-[calc(0.375rem+env(safe-area-inset-bottom))]"
        >
            <ul className="flex *:min-w-0 *:flex-1">
                {ITENS_DA_BARRA.map(({ para, nome, Icone, soNoEndereco }) => (
                    <li key={para}>
                        <NavLink to={para} end={soNoEndereco} className={({ isActive }) => classesDaAba(isActive)}>
                            {({ isActive }) => (
                                <>
                                    <Capsula ativa={isActive}>
                                        <Icone aria-hidden="true" className="size-5.5" />
                                    </Capsula>
                                    {nome}
                                </>
                            )}
                        </NavLink>
                    </li>
                ))}
                <li>
                    <FolhaMais {...props} gatilho={mais} />
                </li>
            </ul>
        </nav>
    );
}

function classesDaAba(ativa: boolean): string {
    return cx(CLASSES_DA_ABA, ativa ? "font-semibold text-brand-secondary" : "text-tertiary");
}

type PropsCapsula = {
    ativa: boolean;
    children: React.ReactNode;
};

function Capsula({ ativa, children }: PropsCapsula) {
    return <span className={cx("flex h-7.5 w-14 items-center justify-center rounded-full", ativa && "bg-brand-solid text-white")}>{children}</span>;
}
