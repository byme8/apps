import { Dialog as Base } from "@base-ui/react/dialog";
import type { ReactNode } from "react";

import { BACKDROP, HEADER, POPUP, TITLE, VIEWPORT } from "../alert-dialog";
import { cn } from "../cn";
import { Notice } from "../feedback/notice";
import { hasPopup } from "../place";

export type DialogWords = {
  children?: ReactNode;
  description?: ReactNode;
  error?: ReactNode;
  title: ReactNode;
};

export type DialogFrame = {
  className?: string;
  initialFocus?: Base.Popup.Props["initialFocus"];
  isBusy?: boolean;
  onClose: () => void;
};

export function DialogBody({ children, description, error, title }: DialogWords) {
  return (
    <div className={cn(HEADER, "gap-4")} data-slot="dialog-body">
      <div className="space-y-2">
        <Base.Title className={TITLE}>{title}</Base.Title>
        {description && (
          <Base.Description
            className="wrap-anywhere text-muted-foreground text-sm"
            render={<div />}
          >
            {description}
          </Base.Description>
        )}
      </div>
      {children}
      {error && <Notice kind="error">{error}</Notice>}
    </div>
  );
}

type ShellProps = DialogFrame & { children: ReactNode; slot: string };

export function DialogShell({ children, className, isBusy = false, slot, ...props }: ShellProps) {
  const { initialFocus, onClose } = props;

  return (
    <Base.Root
      disablePointerDismissal
      onOpenChange={(_, { reason, cancel }) => {
        cancel();

        if (reason === "escape-key" && !isBusy && !hasPopup()) {
          onClose();
        }
      }}
      open
    >
      <Base.Portal>
        <Base.Backdrop className={BACKDROP} />
        <Base.Viewport className={VIEWPORT}>
          <Base.Popup
            aria-busy={isBusy}
            className={cn(POPUP, className)}
            data-slot={slot}
            {...(initialFocus === undefined ? {} : { initialFocus })}
          >
            {children}
          </Base.Popup>
        </Base.Viewport>
      </Base.Portal>
    </Base.Root>
  );
}
