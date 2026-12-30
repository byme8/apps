import { Dialog } from "@base-ui/react/dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { isMac } from "@nobs/ui-kit-web/platform";
import { RefreshCwIcon, TriangleAlertIcon, XIcon } from "lucide-react";
import { type PointerEvent, useEffect, useRef } from "react";

import { intend, useSeen } from "../link/store";
import { Agent } from "./Agents";
import { useNow } from "./clock";
import { guardKeys } from "./guard";
import { closeUsage, leaveUsage, useUsage } from "./open";
import { toldOf } from "./words";

const BACKDROP = [
  "fixed inset-0 z-50 bg-background/60 backdrop-blur-xs transition-opacity duration-150",
  "data-ending-style:opacity-0 data-starting-style:opacity-0 dark:bg-background/64",
  "motion-reduce:transition-none",
].join(" ");

const POPUP = [
  "flex size-full max-h-[60rem] min-h-0 min-w-0 max-w-[80rem] flex-col overflow-hidden",
  "rounded-2xl border border-border bg-background text-foreground shadow-2xl/40 outline-none",
  "transition-[opacity,scale] duration-150 ease-out data-starting-style:scale-[0.985]",
  "data-starting-style:opacity-0 data-ending-style:scale-[0.985] data-ending-style:opacity-0",
  "motion-reduce:transition-none",
].join(" ");

const BEHIND = [
  "fixed inset-0 z-50 flex items-center justify-center px-4 pb-4 sm:px-6 sm:pb-6 lg:p-10",
  isMac ? "pt-11" : "pt-4 sm:pt-6",
].join(" ");

const NOTICES = [
  "flex gap-2 rounded-lg border border-[var(--warning)]/32 bg-[var(--warning)]/4 px-3 py-2.5",
  "text-sm",
].join(" ");

function check(isAsked: boolean): void {
  intend({ kind: "checkLimits", isAsked });
}

function comeAndGo(): () => void {
  const release = guardKeys();

  check(false);

  return () => {
    release();
    setTimeout(leaveUsage);
  };
}

function Head() {
  const isBusy = useSeen(({ limits: { server, agents } }) => {
    return server === "starting" || agents.some(({ isChecking }) => isChecking);
  });

  return (
    <header className="flex h-13 shrink-0 items-center gap-1 border-border border-b pr-3 pl-5">
      <Dialog.Title className="min-w-0 flex-1 truncate font-medium text-sm">Usage</Dialog.Title>
      <Button
        aria-busy={isBusy}
        aria-disabled={isBusy}
        aria-label="Refresh limits"
        data-tip="Refresh limits"
        data-tip-side="bottom"
        onClick={() => !isBusy && check(true)}
        size="icon-sm"
        variant="ghost-muted"
      >
        <RefreshCwIcon className={cn(isBusy && "animate-spin motion-reduce:animate-none")} />
      </Button>
      <Button
        aria-label="Close"
        data-tip="Close (Esc)"
        data-tip-side="bottom"
        onClick={closeUsage}
        size="icon-sm"
        variant="ghost-muted"
      >
        <XIcon />
      </Button>
    </header>
  );
}

function Limits() {
  const limits = useSeen((seen) => seen.limits);
  const now = useNow();
  const { sections, notices, only } = toldOf(limits, now);

  return (
    <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain px-5 py-6">
      <div className="mx-auto flex max-w-4xl flex-col gap-8">
        {only !== null && <p className="text-muted-foreground text-sm">{only}</p>}
        {sections.map((agent) => (
          <Agent agent={agent} key={agent.id} now={now} />
        ))}
        {notices.length > 0 && (
          <div className={NOTICES} role="status">
            <TriangleAlertIcon
              aria-hidden
              className="mt-0.5 size-4 shrink-0 text-[var(--warning)]"
            />
            <div className="wrap-anywhere min-w-0 space-y-1">
              {notices.map((notice) => (
                <p key={notice}>{notice}</p>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

export function Usage() {
  const isOpen = useUsage((usage) => usage.isOpen);
  const surface = useRef<HTMLDivElement>(null);
  const isFromOutside = useRef(false);

  useEffect(() => (isOpen ? comeAndGo() : undefined), [isOpen]);

  const press = ({ target, currentTarget }: PointerEvent): void => {
    isFromOutside.current = target === currentTarget;
  };

  return (
    <Dialog.Root disablePointerDismissal onOpenChange={(_, { cancel }) => cancel()} open={isOpen}>
      <Dialog.Portal>
        <Dialog.Backdrop className={BACKDROP} />
        <Dialog.Viewport
          className={BEHIND}
          data-testid="usage-behind"
          onClick={({ target, currentTarget }) => {
            if (target === currentTarget && isFromOutside.current) {
              closeUsage();
            }
          }}
          onPointerDown={press}
        >
          <Dialog.Popup
            className={POPUP}
            data-usage=""
            finalFocus={false}
            initialFocus={surface}
            ref={surface}
          >
            <Head />
            <Limits />
          </Dialog.Popup>
        </Dialog.Viewport>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
