import { cn } from "./cn";

const BOX = [
  "relative inline-flex size-4 shrink-0 items-center justify-center border border-foreground/55",
  "bg-background not-dark:bg-clip-padding dark:bg-input/32",
].join(" ");

const FILLED = "absolute -inset-px flex items-center justify-center bg-primary";

export function OptionRadio({ checked }: { checked: boolean }) {
  return (
    <span aria-hidden className={cn(BOX, "rounded-full", !checked && "shadow-xs/5")}>
      {checked && (
        <span className={cn(FILLED, "rounded-full")}>
          <span className="size-1.5 rounded-full bg-primary-foreground" />
        </span>
      )}
    </span>
  );
}

export function CheckboxMark({ checked }: { checked: boolean }) {
  return (
    <span aria-hidden className={cn(BOX, "rounded-[.25rem]", !checked && "shadow-xs/5")}>
      {checked && (
        <span className={cn(FILLED, "rounded-[.25rem] text-primary-foreground")}>
          <svg
            className="size-3"
            fill="none"
            stroke="currentColor"
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth="3"
            viewBox="0 0 24 24"
          >
            <path d="M5.252 12.7 10.2 18.63 18.748 5.37" />
          </svg>
        </span>
      )}
    </span>
  );
}
