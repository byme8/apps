import { Dialog as Base } from "@base-ui/react/dialog";
import { hasPopup } from "@nobs/ui-kit-web/place";

import { intend } from "../link/store";
import type { Dialog } from "../link/types";
import { Finder, NAME } from "./Finder";

const BACKDROP = "fixed inset-0 z-50 bg-background/60 backdrop-blur-xs dark:bg-background/64";
const VIEW = "fixed inset-0 z-50 flex flex-col items-center px-4 pt-[16vh] pb-4";

const POPUP = [
  "flex max-h-105 min-h-0 w-full max-w-110 flex-col overflow-hidden rounded-2xl border",
  "border-border bg-popover text-popover-foreground outline-none",
  "shadow-[0_24px_64px_-24px_rgb(0_0_0/65%)]",
].join(" ");

type ParentDialogProps = { dialog: Extract<Dialog, { kind: "parents" }> };

export function ParentDialog({ dialog }: ParentDialogProps) {
  const cancel = (): void => intend({ kind: "decide", dialog: dialog.number, choice: "cancel" });

  return (
    <Base.Root
      onOpenChange={(_, { reason, cancel: refuse }) => {
        refuse();

        if (reason === "outside-press" || (reason === "escape-key" && !hasPopup())) {
          cancel();
        }
      }}
      open
    >
      <Base.Portal>
        <Base.Backdrop className={BACKDROP} data-slot="dialog-backdrop" />
        <Base.Viewport className={VIEW} data-slot="dialog-viewport">
          <Base.Popup
            aria-label={NAME}
            className={POPUP}
            data-slot="dialog-popup"
            finalFocus={false}
          >
            <Finder {...dialog} />
          </Base.Popup>
        </Base.Viewport>
      </Base.Portal>
    </Base.Root>
  );
}
