import { NumberField as Base } from "@base-ui/react/number-field";
import { MinusIcon, PlusIcon } from "lucide-react";

import { cn } from "../cn";

const PAD_PX = 12;

const GROUP = [
  "relative flex w-fit rounded-lg border border-input bg-background text-foreground text-sm",
  "shadow-xs/5 ring-ring/24 transition-shadow not-dark:bg-clip-padding dark:bg-input/32",
  "focus-within:border-ring focus-within:shadow-none focus-within:ring-[3px]",
  "focus-within:ring-inset data-disabled:pointer-events-none data-disabled:opacity-64",
  "[&_svg]:pointer-events-none [&_svg]:size-3.5 [&_svg]:shrink-0",
].join(" ");

const STEP = [
  "relative flex shrink-0 cursor-pointer items-center justify-center px-1.5 text-muted-foreground",
  "transition-colors hover:bg-accent hover:text-foreground",
].join(" ");

const FIELD = [
  "h-6.5 w-9 min-w-0 bg-transparent text-center tabular-nums leading-6.5 outline-none",
  "placeholder:text-foreground",
].join(" ");

export type NumberFieldChange = Base.Root.ChangeEventDetails;

type NumberFieldProps = Omit<Base.Root.Props, "className"> & {
  className?: string;
  digits?: number;
  label: string;
  placeholder?: string;
};

export function NumberField(props: NumberFieldProps) {
  const { className, digits, label, placeholder, ...rest } = props;
  const room = digits === undefined ? {} : { style: { width: `calc(${digits}ch + ${PAD_PX}px)` } };

  return (
    <Base.Root className={className} data-slot="number-field" {...rest}>
      <Base.Group className={GROUP} data-slot="number-field-group">
        <Base.Decrement className={cn(STEP, "rounded-s-[calc(var(--radius-lg)-1px)]")}>
          <MinusIcon />
        </Base.Decrement>
        <Base.Input aria-label={label} className={FIELD} placeholder={placeholder} {...room} />
        <Base.Increment className={cn(STEP, "rounded-e-[calc(var(--radius-lg)-1px)]")}>
          <PlusIcon />
        </Base.Increment>
      </Base.Group>
    </Base.Root>
  );
}
