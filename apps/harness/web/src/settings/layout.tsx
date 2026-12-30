import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

const GROUP = [
  "relative rounded-xl border border-border/60 bg-card/40 text-foreground shadow-xs/5",
  "*:not-first:border-border/50 *:not-first:border-t",
].join(" ");

const COLUMNS = [
  "flex flex-col gap-3 @min-[26rem]/settings-row:grid @min-[26rem]/settings-row:items-center",
  "@min-[26rem]/settings-row:grid-cols-[minmax(0,1fr)_auto] @min-[26rem]/settings-row:gap-6",
].join(" ");

export const SMALL = "text-muted-foreground text-xs";

export function SettingsSection({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="space-y-2.5">
      <h2 className="flex min-h-7 items-center px-4 font-semibold text-base">{title}</h2>
      <div className={GROUP} data-slot="settings-group">
        {children}
      </div>
    </section>
  );
}

type RowProps = { title: string; of?: string; about?: ReactNode; children: ReactNode };

export function SettingsRow({ title, of, about, children }: RowProps) {
  return (
    <div className="@container/settings-row px-4 py-3" data-slot="settings-row">
      <div className={COLUMNS}>
        <div className="min-w-0 space-y-1">
          <h3 className="flex min-h-5 items-center gap-2 font-medium text-sm">
            {title}
            {of && <span className="truncate font-normal text-muted-foreground">{of}</span>}
          </h3>
          {about}
        </div>
        <div className="flex min-w-0 items-center">{children}</div>
      </div>
    </div>
  );
}

export function SettingsNothing({ why }: { why: string }) {
  return <p className={cn(SMALL, "px-4 py-3")}>{why}</p>;
}
