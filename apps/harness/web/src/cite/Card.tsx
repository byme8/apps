import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

import type { Citation } from "../link/types";

const CARD = [
  "min-w-0 rounded-lg bg-black/10 px-2.5 py-1.5 text-start text-[length:var(--text-reading)]",
  "leading-5 dark:bg-black/35",
].join(" ");

const TITLE = "block truncate font-medium text-foreground/80 text-small";

const QUOTE =
  "readable whitespace-pre-wrap wrap-anywhere text-foreground/65 dark:text-muted-foreground";

type CardProps = {
  citation: Citation;
  number: number;
  comment?: ReactNode;
  action?: ReactNode;
};

export function Card({ citation, number, comment, action }: CardProps) {
  const { source, quote, isCode } = citation;

  return (
    <div
      aria-label={`Citation ${number}, ${source}`}
      className="relative flex min-w-0 shrink-0 flex-col gap-1.5"
      role="group"
    >
      <div className={CARD}>
        <span className={cn(TITLE, action && "pe-6")}>{source}</span>
        <div className={cn(QUOTE, isCode && "font-mono text-[length:var(--text-monospace)]")}>
          {quote}
        </div>
      </div>
      {action}
      {comment}
    </div>
  );
}
