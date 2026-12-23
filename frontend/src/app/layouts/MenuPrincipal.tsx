import { LogOut01 } from "@untitledui/icons";
import { Button } from "react-aria-components";
import { NavLink } from "react-router";
import { cx } from "@/utils/cx";
import { NumeroDeBloqueios } from "./NumeroDeBloqueios";
import { ITENS_DA_CONTA, ITENS_PRINCIPAIS, type ItemDeMenu } from "./itens-do-menu";

const CLASSES_DO_ITEM = "flex min-h-11.5 w-full items-center gap-3 rounded-full px-3.5 text-md outline-focus-ring focus-visible:outline-3";

type PropsMenuPrincipal = {
    email?: string;
    bloqueiosAbertos?: number;
    aoSair: () => void;
    estaSaindo: boolean;
};

export function MenuPrincipal({ email, bloqueiosAbertos, aoSair, estaSaindo }: PropsMenuPrincipal) {
    return (
        <nav aria-label="Principal" className="flex flex-1 flex-wrap gap-1 min-[960px]:flex-col min-[960px]:justify-between">
            <ul className="flex flex-wrap gap-1 min-[960px]:flex-col">
                {ITENS_PRINCIPAIS.map((item) => (
                    <ItemDoMenu key={item.para} {...item} bloqueiosAbertos={bloqueiosAbertos} />
                ))}
            </ul>
            <div className="flex flex-wrap gap-1 min-[960px]:flex-col min-[960px]:gap-3">
                <ul className="flex flex-wrap gap-1 min-[960px]:flex-col">
                    {ITENS_DA_CONTA.map((item) => (
                        <ItemDoMenu key={item.para} {...item} />
                    ))}
                    <li>
                        <Button onPress={aoSair} isPending={estaSaindo} className={cx(CLASSES_DO_ITEM, "cursor-pointer text-primary hover:bg-tertiary")}>
                            <LogOut01 aria-hidden="true" className="size-5 shrink-0" />
                            Sair
                        </Button>
                    </li>
                </ul>
                {email && <p className="hidden px-3.5 text-sm wrap-anywhere text-tertiary min-[960px]:block">{email}</p>}
            </div>
        </nav>
    );
}

type PropsItemDoMenu = ItemDeMenu & { bloqueiosAbertos?: number };

function ItemDoMenu({ para, nome, Icone, soNoEndereco = false, mostraBloqueiosAbertos, bloqueiosAbertos }: PropsItemDoMenu) {
    return (
        <li>
            <NavLink to={para} end={soNoEndereco} className={classesDoLink}>
                <Icone aria-hidden="true" className="size-5 shrink-0" />
                {nome}
                {mostraBloqueiosAbertos && <NumeroDeBloqueios total={bloqueiosAbertos} />}
            </NavLink>
        </li>
    );
}

function classesDoLink({ isActive }: { isActive: boolean }): string {
    return cx(CLASSES_DO_ITEM, isActive ? "bg-primary font-semibold text-brand-secondary" : "text-primary hover:bg-tertiary");
}
