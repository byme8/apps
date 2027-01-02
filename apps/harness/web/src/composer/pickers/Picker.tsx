import { cn } from "@nobs/ui-kit-web/cn";
import { useEffect, useRef } from "react";

import { useInNewTask } from "../../link/box";
import { keepFocus } from "../../requests/focus";
import { PICKER_BELOW, PICKER_PANEL } from "../surface";
import { pick } from "./keys";
import { PICKER, rowId } from "./names";
import type { PickRow } from "./rows";
import { closePicker, useShown } from "./state";

const ROW = [
  "flex h-7 w-full shrink-0 cursor-pointer items-center gap-2 rounded-[var(--radius-button)] px-2",
  "text-small hover:bg-foreground/[0.08]",
].join(" ");

type RowProps = { row: PickRow; at: number; isLit: boolean };

function Row({ row, at, isLit }: RowProps) {
  const line = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (isLit) {
      line.current?.scrollIntoView({ block: "nearest" });
    }
  }, [isLit, row.written]);

  return (
    <div
      aria-selected={isLit}
      className={cn(ROW, isLit && "bg-foreground/[0.08]")}
      id={rowId(at)}
      onClick={() => pick(row)}
      ref={line}
      role="option"
    >
      <span className="max-w-1/2 shrink-0 truncate font-medium">{row.name}</span>
      <span className="min-w-0 flex-1 truncate text-muted-foreground">{row.detail}</span>
    </div>
  );
}

function useClosedOutside(isOpen: boolean) {
  const panel = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!isOpen) {
      return undefined;
    }

    const press = ({ target }: PointerEvent): void => {
      if (target instanceof Node && !panel.current?.contains(target)) {
        closePicker();
      }
    };

    document.addEventListener("pointerdown", press, true);

    return () => document.removeEventListener("pointerdown", press, true);
  }, [isOpen]);

  return panel;
}

export function Picker() {
  const { word, rows, cursor, note } = useShown();
  const isOpen = rows.length > 0 || note !== null;
  const panel = useClosedOutside(isOpen);
  const isBelow = useInNewTask();

  if (!word || !isOpen) {
    return null;
  }

  return (
    <div className={isBelow ? PICKER_BELOW : PICKER_PANEL} onMouseDown={keepFocus} ref={panel}>
      {rows.length > 0 && (
        <div
          aria-label={word.source === "files" ? "Files" : "Commands"}
          className="max-h-[min(224px,50vh)] overflow-y-auto overscroll-contain"
          id={PICKER}
          role="listbox"
        >
          {rows.map((row, at) => (
            <Row at={at} isLit={at === cursor} key={row.written} row={row} />
          ))}
        </div>
      )}
      {note && (
        <p className="px-2 py-1.5 text-muted-foreground text-small" role="status">
          {note}
        </p>
      )}
    </div>
  );
}
