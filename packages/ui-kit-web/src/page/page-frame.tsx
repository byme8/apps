import type { ComponentProps, ReactNode } from "react";

import { cn } from "../cn";

const SKIP = [
  "fixed top-2 left-2 z-[150] -translate-y-16 rounded-lg border border-border bg-popover px-3",
  "py-1.5 font-medium text-popover-foreground text-sm shadow-md/5 outline-none ring-ring",
  "focus:translate-y-0 focus-visible:ring-2",
].join(" ");

const SIDE =
  "sticky top-0 flex h-dvh shrink-0 flex-col border-border border-r bg-card text-foreground";

const SIDE_PX = 240;

type PageFrameProps = {
  children: ReactNode;
  side: ReactNode;
  sideWidth?: number;
  skip?: string;
};

export function PageFrame(props: PageFrameProps) {
  const { children, side, sideWidth = SIDE_PX, skip = "Skip to content" } = props;

  return (
    <div className="flex min-h-dvh bg-background" data-slot="page-frame">
      <a className={SKIP} href="#main">
        {skip}
      </a>
      <header className={SIDE} data-slot="page-side" style={{ width: sideWidth }}>
        {side}
      </header>
      <main className="min-w-0 flex-1 outline-none" id="main" tabIndex={-1}>
        {children}
      </main>
    </div>
  );
}

export function PageBody({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      className={cn("mx-auto flex w-full max-w-6xl flex-col gap-6 px-8 pt-6 pb-12", className)}
      data-slot="page-body"
      {...props}
    />
  );
}
