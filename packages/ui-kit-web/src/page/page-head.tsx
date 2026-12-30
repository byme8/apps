import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";
import { Children, type ReactNode } from "react";

import { cn } from "../cn";

const CRUMB = [
  "rounded-sm outline-none hover:text-foreground hover:underline focus-visible:ring-2",
  "focus-visible:ring-ring aria-[current=page]:text-foreground",
].join(" ");

type PageHeadProps = {
  actions?: ReactNode;
  children?: ReactNode;
  crumbs?: ReactNode;
  description?: ReactNode;
  title: ReactNode;
};

export function PageHead({ actions, children, crumbs, description, title }: PageHeadProps) {
  return (
    <div className="flex flex-col gap-3" data-slot="page-head">
      {crumbs}
      <div className="flex flex-wrap items-start justify-between gap-x-6 gap-y-3">
        <div className="min-w-0 flex-1 space-y-1">
          <h1 className="wrap-anywhere font-semibold text-xl leading-snug">{title}</h1>
          {description && (
            <p className="wrap-anywhere max-w-3xl text-muted-foreground text-sm">{description}</p>
          )}
        </div>
        {actions && <div className="flex shrink-0 flex-wrap items-center gap-2">{actions}</div>}
      </div>
      {children}
    </div>
  );
}

export function Crumbs({
  children,
  label = "Breadcrumb",
}: {
  children: ReactNode;
  label?: string;
}) {
  return (
    <nav aria-label={label} data-slot="crumbs">
      <ol className="flex flex-wrap items-center gap-1.5 text-muted-foreground text-sm">
        {Children.toArray(children).map((crumb, at) => (
          <li className="flex items-center gap-1.5" key={at}>
            {at > 0 && <span aria-hidden>/</span>}
            {crumb}
          </li>
        ))}
      </ol>
    </nav>
  );
}

export function Crumb({ className, render, ...props }: useRender.ComponentProps<"a">) {
  const own = { className: cn(CRUMB, className), "data-slot": "crumb" };

  return useRender({ defaultTagName: "a", props: mergeProps<"a">(own, props), render });
}

export function Facts({ children }: { children: ReactNode }) {
  return (
    <dl className="flex flex-wrap gap-x-8 gap-y-2 text-sm" data-slot="facts">
      {children}
    </dl>
  );
}

export function Fact({ children, label }: { children: ReactNode; label: string }) {
  return (
    <div className="flex min-w-0 gap-2" data-slot="fact">
      <dt className="shrink-0 text-muted-foreground">{label}</dt>
      <dd className="wrap-anywhere min-w-0">{children}</dd>
    </div>
  );
}
