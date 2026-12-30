import type { ReactNode } from "react";

import { FOOTER } from "../alert-dialog";
import { Button } from "../button";
import { DialogBody, type DialogFrame, DialogShell, type DialogWords } from "./shell";

type PanelDialogProps = DialogFrame & DialogWords & { footer?: ReactNode };

export function PanelDialog({ children, footer, ...props }: PanelDialogProps) {
  const { description, error, title, ...frame } = props;

  return (
    <DialogShell {...frame} slot="panel-dialog">
      <DialogBody description={description} error={error} title={title}>
        {children}
      </DialogBody>
      <div className={FOOTER} data-slot="panel-dialog-footer">
        {footer ?? (
          <Button disabled={frame.isBusy} onClick={frame.onClose}>
            Close
          </Button>
        )}
      </div>
    </DialogShell>
  );
}
