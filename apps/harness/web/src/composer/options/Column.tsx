import { cn } from "@nobs/ui-kit-web/cn";
import { Kbd } from "@nobs/ui-kit-web/kbd";
import { isMac } from "@nobs/ui-kit-web/platform";
import { CheckIcon } from "lucide-react";
import { type ReactNode, useEffect, useRef } from "react";

import { keepFocus } from "../../requests/focus";
import { type Line, NUMBERED, type Value } from "./lines";

const ROW = [
  "flex h-8 w-full shrink-0 cursor-pointer items-center gap-2 rounded-sm px-2 text-foreground",
  "text-sm hover:bg-foreground/[0.09]",
].join(" ");

const LIST = [
  "flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto overscroll-contain px-2 pt-2.5 pb-1.5",
  "outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
].join(" ");

const HEAD = [
  "mx-3 mt-2.5 flex h-8.25 shrink-0 items-center gap-2 border-border/70 border-b pb-1.5 text-sm",
  "text-muted-foreground transition-colors has-[input:focus]:border-ring",
].join(" ");

const TEXTS = {
  agent: "shrink-0 px-2 pb-1 font-medium text-foreground text-xs not-first:pt-3",
  blocked: "shrink-0 px-2 pb-1 text-muted-foreground text-xs",
  group: "shrink-0 truncate px-2 pt-1.5 text-muted-foreground text-xs",
};

const DRAWN = isMac ? "\u2318" : "Ctrl+";
const SPOKEN = isMac ? "Meta+" : "Control+";

export function ColumnHead({ children }: { children: ReactNode }) {
  return <div className={HEAD}>{children}</div>;
}

type RowProps = {
  id: string;
  isCheckLast: boolean;
  isLit: boolean;
  onPick: (value: Value) => void;
  reason: string | null;
  value: Value;
};

function Row({ id, isCheckLast, isLit, onPick, reason, value }: RowProps) {
  const { name, agent, about, isCurrent, isBlocked, number } = value;
  const isNumbered = number !== null && number <= NUMBERED;
  const tip = isBlocked ? reason : about;
  const check = isCurrent && <CheckIcon aria-hidden className="size-3.5 shrink-0" />;

  return (
    <div
      aria-description={isBlocked && reason ? reason : undefined}
      aria-disabled={isBlocked || undefined}
      aria-keyshortcuts={isNumbered ? `${SPOKEN}${String(number)}` : undefined}
      aria-label={agent ? `${name}, ${agent}` : name}
      aria-selected={isCurrent}
      className={cn(ROW, isLit && "bg-foreground/[0.09]", isBlocked && "cursor-default opacity-64")}
      data-lit={isLit || undefined}
      data-tip={tip ?? undefined}
      id={id}
      onClick={() => !isBlocked && onPick(value)}
      onMouseDown={keepFocus}
      role="option"
    >
      <span className={cn("min-w-0 truncate", isCheckLast && "flex-1")}>{name}</span>
      {check}
      {isNumbered && <Kbd className="ml-auto">{`${DRAWN}${String(number)}`}</Kbd>}
    </div>
  );
}

type LinesProps = {
  isCheckLast?: boolean;
  lines: Line[];
  lit: Value | undefined;
  name: string;
  onPick: (value: Value) => void;
  reason: string | null;
};

export function rowId(name: string, { key }: Value): string {
  return `${name}-${key.replaceAll(/\s/g, "_")}`;
}

function useLitInView(lit: Value | undefined, lines: Line[]) {
  const rows = useRef<HTMLDivElement>(null);
  const key = lit?.key;

  useEffect(() => {
    const row = rows.current?.querySelector("[data-lit], [aria-selected=true]");

    row?.scrollIntoView({ block: "nearest" });
  }, [key, lines.length]);

  return rows;
}

function Lines({ isCheckLast = false, lines, lit, name, onPick, reason }: LinesProps) {
  return lines.map((line) => {
    return line.kind === "value" ? (
      <Row
        id={rowId(name, line)}
        isCheckLast={isCheckLast}
        isLit={line.key === lit?.key}
        key={line.key}
        onPick={onPick}
        reason={reason}
        value={line}
      />
    ) : (
      <div className={TEXTS[line.kind]} key={line.key} role="presentation">
        {line.text}
      </div>
    );
  });
}

export function Column({ label, ...shown }: LinesProps & { label: string }) {
  const { lines, lit, name } = shown;
  const rows = useLitInView(lit, lines);

  return (
    <div
      aria-activedescendant={lit ? rowId(name, lit) : undefined}
      aria-label={label}
      className={LIST}
      id={name}
      role="listbox"
      tabIndex={0}
    >
      <div className="contents" ref={rows}>
        <Lines {...shown} />
      </div>
      {lines.length === 0 && (
        <p className="flex h-8 items-center justify-center text-muted-foreground text-sm">
          No models found
        </p>
      )}
    </div>
  );
}
