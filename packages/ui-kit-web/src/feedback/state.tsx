import { CircleAlertIcon, LoaderCircleIcon } from "lucide-react";
import type { ReactNode } from "react";

import { cn } from "../cn";

const AREA = "flex flex-col items-center justify-center gap-2 px-6 text-center text-sm";
const SPINNER = "size-4 shrink-0 animate-spin motion-reduce:animate-none";

type Placed = { isPage?: boolean };

function areaOf(isPage: boolean): string {
  return cn(AREA, isPage ? "min-h-[60dvh]" : "py-10");
}

type StateProps = Placed & { action?: ReactNode; children?: ReactNode; title: string };

function Words({ children, isPage, title }: Omit<StateProps, "action">) {
  const Title = isPage ? "h1" : "p";

  return (
    <>
      <Title className={isPage ? "font-semibold text-xl leading-snug" : "font-medium"}>
        {title}
      </Title>
      {children && <div className="wrap-anywhere max-w-md text-muted-foreground">{children}</div>}
    </>
  );
}

export function EmptyState({ action, children, isPage = false, title }: StateProps) {
  return (
    <div className={areaOf(isPage)} data-slot="empty-state">
      <Words isPage={isPage} title={title}>
        {children}
      </Words>
      {action && <div className="mt-2 flex gap-2">{action}</div>}
    </div>
  );
}

export function ErrorState({ action, children, isPage = false, title }: StateProps) {
  return (
    <div className={areaOf(isPage)} data-slot="error-state" role="alert">
      <CircleAlertIcon aria-hidden className="size-5 text-destructive-foreground" />
      <Words isPage={isPage} title={title}>
        {children}
      </Words>
      {action && <div className="mt-2 flex gap-2">{action}</div>}
    </div>
  );
}

export function LoadingState({ isPage = false, label }: Placed & { label: string }) {
  return (
    <div
      className={cn(areaOf(isPage), "text-muted-foreground")}
      data-slot="loading-state"
      role="status"
    >
      <LoaderCircleIcon aria-hidden className={SPINNER} />
      {label}
    </div>
  );
}
