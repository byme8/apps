import { cn } from "@nobs/ui-kit-web/cn";
import { Kbd } from "@nobs/ui-kit-web/kbd";
import { CheckboxMark, OptionRadio } from "@nobs/ui-kit-web/option-mark";
import { useEffect, useId, useRef } from "react";

import type { Offer } from "../link/types";
import { keepFocus } from "./focus";
import { digitWhileTyping } from "./keys";

const DIGITS = 9;

const ROW = [
  "-mx-1.5 flex cursor-pointer items-start gap-2.5 rounded-md py-1.5 ps-1.5",
  "hover:bg-foreground/4",
].join(" ");

const CHOICE = [
  "flex max-w-full cursor-pointer items-start gap-2.5 rounded-sm text-start font-medium",
  "text-[14px]/5 outline-none",
  "focus-visible:outline-solid focus-visible:outline-2 focus-visible:outline-offset-2",
  "focus-visible:outline-ring",
].join(" ");

const PREVIEW = [
  "mt-1.5 overflow-x-auto whitespace-pre rounded-md bg-card px-3 py-2 font-mono",
  "text-[length:var(--text-monospace)] leading-normal",
].join(" ");

type OptionRowProps = {
  offer: Offer;
  at: number;
  isPicked: boolean;
  isMultiple: boolean;
  isTyping: boolean;
  onPick: () => void;
};

type ChoiceProps = Pick<OptionRowProps, "isPicked" | "isMultiple"> & {
  label: string;
  about: string | undefined;
};

function Choice({ label, about, isPicked, isMultiple }: ChoiceProps) {
  const Mark = isMultiple ? CheckboxMark : OptionRadio;

  return (
    <button
      aria-checked={isPicked}
      aria-describedby={about}
      aria-label={label}
      className={cn(CHOICE, isPicked ? "text-foreground" : "text-foreground/70")}
      data-choice
      role={isMultiple ? "checkbox" : "radio"}
      tabIndex={0}
      type="button"
    >
      <span className="flex h-5 shrink-0 items-center">
        <Mark checked={isPicked} />
      </span>
      <span className="min-w-0 break-words">{label}</span>
    </button>
  );
}

export function OptionRow({ offer, at, isTyping, onPick, ...choice }: OptionRowProps) {
  const { label, description, preview } = offer;
  const id = useId();
  const row = useRef<HTMLDivElement>(null);
  const about = description.trim() === "" ? undefined : id;

  useEffect(() => {
    if (choice.isPicked) {
      row.current?.scrollIntoView({ block: "nearest" });
    }
  }, [choice.isPicked]);

  return (
    <div className={ROW} onClick={onPick} onMouseDown={keepFocus} ref={row}>
      <div className="min-w-0 flex-1">
        <Choice about={about} label={label} {...choice} />
        <div className="ps-6.5">
          {about && (
            <p className="mt-0.5 break-words text-[11px]/4 text-muted-foreground" id={about}>
              {description}
            </p>
          )}
          {preview !== null && <div className={PREVIEW}>{preview}</div>}
        </div>
      </div>
      {at < DIGITS && (
        <span className="flex h-5 min-w-6 shrink-0 items-center justify-end">
          <Kbd>{isTyping ? digitWhileTyping(at + 1) : at + 1}</Kbd>
        </span>
      )}
    </div>
  );
}
