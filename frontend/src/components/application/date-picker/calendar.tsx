import type { PropsWithChildren, ReactNode } from "react";
import { Fragment, useState } from "react";
import { ChevronLeft, ChevronRight } from "@untitledui/icons";
import type { CalendarProps as AriaCalendarProps, DateValue } from "react-aria-components";
import {
    Calendar as AriaCalendar,
    CalendarContext as AriaCalendarContext,
    CalendarGrid as AriaCalendarGrid,
    CalendarGridBody as AriaCalendarGridBody,
    CalendarGridHeader as AriaCalendarGridHeader,
    CalendarHeaderCell as AriaCalendarHeaderCell,
    Heading as AriaHeading,
    useSlottedContext,
} from "react-aria-components";
import { Button } from "@/components/base/buttons/button";
import { cx } from "@/utils/cx";
import { CalendarCell } from "./cell";

export const CalendarContextProvider = ({ children }: PropsWithChildren) => {
    const [value, setValue] = useState<DateValue | null>(null);
    const [focusedValue, onFocusChange] = useState<DateValue | undefined>();

    // React Aria's Calendar context widened `onChange` to support multiple selection
    // (`selectionMode="multiple"`). This calendar is single-select, so collapse any
    // array value down to the first entry.
    const onChange = (next: DateValue | readonly DateValue[] | null) => {
        setValue(Array.isArray(next) ? (next[0] ?? null) : next);
    };

    return <AriaCalendarContext.Provider value={{ value, onChange, focusedValue, onFocusChange }}>{children}</AriaCalendarContext.Provider>;
};

interface CalendarProps extends AriaCalendarProps<DateValue> {
    /** The dates to highlight. */
    highlightedDates?: DateValue[];
    /** The content to render between the header and the calendar grid. */
    children?: ReactNode;
}

export const Calendar = ({ highlightedDates, className, children, ...props }: CalendarProps) => {
    const context = useSlottedContext(AriaCalendarContext);

    const ContextWrapper = context ? Fragment : CalendarContextProvider;

    return (
        <ContextWrapper>
            <AriaCalendar {...props} className={(state) => cx("flex flex-col gap-2", typeof className === "function" ? className(state) : className)}>
                <header className="flex items-center justify-between">
                    <Button
                        slot="previous"
                        iconLeading={ChevronLeft}
                        size="md"
                        color="tertiary"
                        className="size-11 min-h-0 *:data-icon:text-primary hover:*:data-icon:text-primary"
                    />
                    <AriaHeading className="text-lg font-bold text-primary first-letter:uppercase" />
                    <Button
                        slot="next"
                        iconLeading={ChevronRight}
                        size="md"
                        color="tertiary"
                        className="size-11 min-h-0 *:data-icon:text-primary hover:*:data-icon:text-primary"
                    />
                </header>

                {children}

                <AriaCalendarGrid weekdayStyle="short" className="w-full table-fixed">
                    <AriaCalendarGridHeader>
                        {(day) => (
                            <AriaCalendarHeaderCell className="p-0">
                                <div className="flex h-9 items-center justify-center text-[min(0.875rem,4vw)] font-medium text-tertiary">{day.slice(0, 3)}</div>
                            </AriaCalendarHeaderCell>
                        )}
                    </AriaCalendarGridHeader>
                    <AriaCalendarGridBody className="[&_td]:p-0">
                        {(date) => (
                            <CalendarCell date={date} isHighlighted={highlightedDates?.some((highlightedDate) => date.compare(highlightedDate) === 0)} />
                        )}
                    </AriaCalendarGridBody>
                </AriaCalendarGrid>
            </AriaCalendar>
        </ContextWrapper>
    );
};
