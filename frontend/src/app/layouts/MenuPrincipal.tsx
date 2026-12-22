import type { FC } from "react";
import { Home02, Key01, LogOut01, Route } from "@untitledui/icons";
import { Button } from "react-aria-components";
import { NavLink } from "react-router";
import { cx } from "@/utils/cx";

const CLASSES_DO_ITEM = "flex min-h-11.5 w-full items-center gap-3 rounded-full px-3.5 text-md outline-focus-ring focus-visible:outline-3";

type PropsMenuPrincipal = {
    aoSair: () => void;
    estaSaindo: boolean;
};

export function MenuPrincipal({ aoSair, estaSaindo }: PropsMenuPrincipal) {
    return (
        <nav aria-label="Principal" className="flex flex-1 flex-wrap gap-1 min-[960px]:flex-col min-[960px]:justify-between">
            <ul className="flex flex-wrap gap-1 min-[960px]:flex-col">
                <ItemDoMenu para="/" nome="Início" Icone={Home02} soNoEndereco />
                <ItemDoMenu para="/roadmap" nome="Roadmap" Icone={Route} />
            </ul>
            <ul className="flex flex-wrap gap-1 min-[960px]:flex-col">
                <ItemDoMenu para="/configuracoes/ia" nome="Chave de IA" Icone={Key01} />
                <li>
                    <Button onPress={aoSair} isPending={estaSaindo} className={cx(CLASSES_DO_ITEM, "cursor-pointer text-primary hover:bg-tertiary")}>
                        <LogOut01 aria-hidden="true" className="size-5 shrink-0" />
                        Sair
                    </Button>
                </li>
            </ul>
        </nav>
    );
}

type PropsItemDoMenu = {
    para: string;
    nome: string;
    Icone: FC<{ className?: string; "aria-hidden"?: "true" }>;
    /** Sem isto, o item também fica ativo nas telas abaixo dele. */
    soNoEndereco?: boolean;
};

function ItemDoMenu({ para, nome, Icone, soNoEndereco = false }: PropsItemDoMenu) {
    return (
        <li>
            <NavLink to={para} end={soNoEndereco} className={classesDoLink}>
                <Icone aria-hidden="true" className="size-5 shrink-0" />
                {nome}
            </NavLink>
        </li>
    );
}

function classesDoLink({ isActive }: { isActive: boolean }): string {
    return cx(CLASSES_DO_ITEM, isActive ? "bg-primary font-semibold text-brand-secondary" : "text-primary hover:bg-tertiary");
}
