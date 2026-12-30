import type { ReactNode } from "react";

type ShownProps = { children: ReactNode; from: string; title: string };

export function Shown({ children, from, title }: ShownProps) {
  return (
    <section aria-label={title} className="flex flex-col gap-3">
      <div className="flex items-baseline gap-3">
        <h2 className="font-semibold text-base">{title}</h2>
        <code className="font-mono text-muted-foreground text-xs">@nobs/ui-kit-web/{from}</code>
      </div>
      {children}
    </section>
  );
}

export function Line({ children }: { children: ReactNode }) {
  return <div className="flex flex-wrap items-center gap-3">{children}</div>;
}
