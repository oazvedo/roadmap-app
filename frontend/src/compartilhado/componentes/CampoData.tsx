import { type CalendarDate, getLocalTimeZone, parseDate, today } from "@internationalized/date";
import { Calendar as IconeCalendario } from "@untitledui/icons";
import { DatePicker, type DateValue, Dialog, I18nProvider, Popover } from "react-aria-components";
import { Calendar } from "@/components/application/date-picker/calendar";
import { Button } from "@/components/base/buttons/button";
import { HintText } from "@/components/base/input/hint-text";
import { InputDateBase } from "@/components/base/input/input-date";
import { Label } from "@/components/base/input/label";
import { cx } from "@/utils/cx";

const FORMATO_DATA = /^\d{4}-\d{2}-\d{2}$/;

type PropsCampoData = {
    rotulo: string;
    /** AAAA-MM-DD, ou vazio sem data. */
    valor: string;
    aoMudar: (valor: string) => void;
    minimo?: string;
    maximo?: string;
    erro?: string;
    podeLimpar?: boolean;
    className?: string;
};

export function CampoData({ rotulo, valor, aoMudar, minimo, maximo, erro, podeLimpar, className }: PropsCampoData) {
    function aoEscolher(data: DateValue | null) {
        aoMudar(data?.toString() ?? "");
    }

    return (
        <I18nProvider locale="pt-BR">
            <DatePicker
                value={lerData(valor)}
                onChange={aoEscolher}
                minValue={lerData(minimo)}
                maxValue={lerData(maximo)}
                isInvalid={Boolean(erro)}
                className={cx("flex w-full flex-col gap-1.5", className)}
            >
                <Label>{rotulo}</Label>
                <div className="relative">
                    <InputDateBase className="h-auto min-h-12.5 flex-wrap pr-12" tooltipClassName="right-13" />
                    <Button
                        size="md"
                        color="tertiary"
                        iconLeading={IconeCalendario}
                        className="absolute inset-y-0 right-0.75 my-auto size-11 min-h-0 *:data-icon:text-primary hover:*:data-icon:text-primary"
                    />
                </div>
                {erro && <HintText isInvalid>{erro}</HintText>}
                <Popover
                    offset={8}
                    containerPadding={8}
                    placement="bottom start"
                    className="calendario w-84 max-w-[calc(100vw-1rem)] origin-(--trigger-anchor-point) overflow-y-auto rounded-[26px] bg-primary p-3 shadow-xl ring-1 ring-secondary"
                >
                    <Dialog className="outline-hidden">
                        {({ close }) => (
                            <>
                                <Calendar />
                                <AtalhosData
                                    temHoje={estaNoLimite(dataDeHoje(), minimo, maximo)}
                                    temLimpar={Boolean(podeLimpar && valor)}
                                    aoEscolher={aoMudar}
                                    aoFechar={close}
                                />
                            </>
                        )}
                    </Dialog>
                </Popover>
            </DatePicker>
        </I18nProvider>
    );
}

type PropsAtalhosData = {
    temHoje: boolean;
    temLimpar: boolean;
    aoEscolher: (valor: string) => void;
    aoFechar: () => void;
};

function AtalhosData({ temHoje, temLimpar, aoEscolher, aoFechar }: PropsAtalhosData) {
    function aoEscolherHoje() {
        aoEscolher(dataDeHoje());
        aoFechar();
    }

    function aoLimpar() {
        aoEscolher("");
        aoFechar();
    }

    if (!temHoje && !temLimpar) {
        return null;
    }

    return (
        <div className="mt-2 flex justify-between border-t border-secondary pt-2">
            {temHoje && (
                <Button slot={null} size="md" color="tertiary" onPress={aoEscolherHoje}>
                    Hoje
                </Button>
            )}
            {temLimpar && (
                <Button slot={null} size="md" color="tertiary" onPress={aoLimpar}>
                    Limpar
                </Button>
            )}
        </div>
    );
}

function dataDeHoje(): string {
    return today(getLocalTimeZone()).toString();
}

function estaNoLimite(data: string, minimo?: string, maximo?: string): boolean {
    return (!minimo || data >= minimo) && (!maximo || data <= maximo);
}

function lerData(texto?: string): CalendarDate | null {
    if (!texto || !FORMATO_DATA.test(texto)) {
        return null;
    }
    return parseDate(texto);
}
