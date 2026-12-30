import type { ReactNode } from "react";

import { cn } from "../cn";

const ROW = [
  "flex items-start gap-3 rounded-lg border border-transparent px-3 py-2 text-sm",
  "hover:bg-[var(--control-hover)]",
].join(" ");

const CURRENT = "border-border bg-popover hover:bg-popover dark:bg-accent dark:hover:bg-accent";

export function List({ children, label }: { children: ReactNode; label: string }) {
  return (
    <ul aria-label={label} className="flex flex-col gap-0.5" data-slot="list">
      {children}
    </ul>
  );
}

type ListRowProps = {
  actions?: ReactNode;
  details?: ReactNode;
  isCurrent?: boolean;
  lead?: ReactNode;
  note?: ReactNode;
  title: ReactNode;
};

export function ListRow({ actions, details, isCurrent = false, lead, note, title }: ListRowProps) {
  return (
    <li
      aria-current={isCurrent || undefined}
      className={cn(ROW, isCurrent && CURRENT)}
      data-slot="list-row"
    >
      {lead && <span className="flex h-5 shrink-0 items-center">{lead}</span>}
      <div className="min-w-0 flex-1 space-y-0.5">
        <div className="flex flex-wrap items-center gap-x-2 font-medium">{title}</div>
        {note && <p className="wrap-anywhere text-foreground/80">{note}</p>}
        {details && (
          <div className="flex flex-wrap gap-x-3 text-muted-foreground text-xs">{details}</div>
        )}
      </div>
      {actions && <div className="flex shrink-0 items-center gap-1">{actions}</div>}
    </li>
  );
}
