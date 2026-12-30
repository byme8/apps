import type { ComponentProps, ReactNode } from "react";

import { cn } from "../cn";
import { useOverflow } from "./useOverflow";

const BOX = [
  "relative overflow-x-auto rounded-xl border border-border/60 bg-card/40 shadow-xs/5 outline-none",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

const HEADER = "h-9 whitespace-nowrap px-4 text-left font-medium text-muted-foreground text-xs";
const CELL = "px-4 py-2.5 text-left align-top font-normal";
const NUMBER = "whitespace-nowrap text-right tabular-nums";
const INDENT_PX = 20;
const PAD_PX = 16;

type TableProps = { children: ReactNode; className?: string; head: ReactNode; label: string };

export function Table({ children, className, head, label }: TableProps) {
  const [box, isTooWide] = useOverflow<HTMLDivElement>();
  const reach = isTooWide ? { "aria-label": label, role: "region", tabIndex: 0 } : {};

  return (
    <div className={cn(BOX, className)} data-slot="table-box" ref={box} {...reach}>
      <table aria-label={label} className="w-full border-collapse text-sm" data-slot="table">
        <thead className="border-border border-b">
          <tr>{head}</tr>
        </thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  );
}

type OfColumn = { isNumber?: boolean };

export function TableColumn({ className, isNumber, ...props }: ComponentProps<"th"> & OfColumn) {
  return <th className={cn(HEADER, isNumber && "text-right", className)} scope="col" {...props} />;
}

export function TableRow({ className, ...props }: ComponentProps<"tr">) {
  const own = "not-first:border-border/50 not-first:border-t hover:bg-[var(--control-hover)]/50";

  return <tr className={cn(own, className)} data-slot="table-row" {...props} />;
}

type TableNameProps = ComponentProps<"th"> & { level?: number };

export function TableName({ children, className, level = 0, style, ...props }: TableNameProps) {
  const inset = level > 0 ? { paddingInlineStart: PAD_PX + level * INDENT_PX } : {};

  return (
    <th
      className={cn(CELL, "min-w-48", className)}
      data-slot="table-name"
      scope="row"
      style={{ ...inset, ...style }}
      {...props}
    >
      {level > 0 && <span className="sr-only">Level {level + 1}: </span>}
      {children}
    </th>
  );
}

type TableCellProps = ComponentProps<"td"> & OfColumn & { isMuted?: boolean };

export function TableCell({ className, isMuted, isNumber, ...props }: TableCellProps) {
  const own = cn(CELL, isNumber && NUMBER, isMuted && "text-muted-foreground", className);

  return <td className={own} data-slot="table-cell" {...props} />;
}

export function TableActions({ children }: { children: ReactNode }) {
  return (
    <td className="w-px whitespace-nowrap px-3 py-1.5 align-top" data-slot="table-actions">
      <div className="flex justify-end gap-1">{children}</div>
    </td>
  );
}

export function TableNothing({ children, columns }: { children: ReactNode; columns: number }) {
  return (
    <tr data-slot="table-nothing">
      <td className="px-4 py-8 text-center text-muted-foreground" colSpan={columns}>
        {children}
      </td>
    </tr>
  );
}
