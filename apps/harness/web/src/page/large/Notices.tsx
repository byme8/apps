import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

const LINE = "readable shrink-0 border-b border-border/60 px-4 py-1.5 text-small";

export const WARNS = "border-warning/20 bg-warning/8 text-warning";

export function Notice({ children, className }: { children: ReactNode; className?: string }) {
  return (
    <p className={cn(LINE, className)} role="status">
      {children}
    </p>
  );
}

export function Notices({ note, hosts }: { note: string | null; hosts: string[] }) {
  return (
    <>
      {note !== null && <Notice className={WARNS}>{note}</Notice>}
      {hosts.length > 0 && (
        <Notice className="text-muted-foreground">
          This page tried to load from {hosts.join(", ")}, which is not allowed.
        </Notice>
      )}
    </>
  );
}
