import type { FormEvent } from "react";

import { FOOTER } from "../alert-dialog";
import { Button } from "../button";
import { DialogBody, type DialogFrame, DialogShell, type DialogWords } from "./shell";

type Confirming = { canConfirm?: boolean; confirm: string; isDestructive?: boolean };

type FormDialogProps = DialogFrame & DialogWords & Confirming & { onSubmit: () => void };

type FootProps = Required<Confirming & Pick<DialogFrame, "isBusy" | "onClose">>;

function Foot({ canConfirm, confirm, isBusy, isDestructive, onClose }: FootProps) {
  return (
    <div className={FOOTER} data-slot="form-dialog-footer">
      <Button disabled={isBusy} onClick={onClose}>
        Cancel
      </Button>
      <Button
        aria-disabled={isBusy}
        disabled={!canConfirm}
        type="submit"
        variant={isDestructive ? "destructive" : "default"}
      >
        {confirm}
      </Button>
    </div>
  );
}

export function FormDialog({ canConfirm = true, confirm, onSubmit, ...props }: FormDialogProps) {
  const { children, description, error, isDestructive = false, title, ...frame } = props;
  const { isBusy = false, onClose } = frame;

  const submit = (event: FormEvent): void => {
    event.preventDefault();
    event.stopPropagation();

    if (canConfirm && !isBusy) {
      onSubmit();
    }
  };

  return (
    <DialogShell {...frame} slot="form-dialog">
      <form className="contents" noValidate onSubmit={submit}>
        <DialogBody description={description} error={error} title={title}>
          {children}
        </DialogBody>
        <Foot {...{ canConfirm, confirm, isBusy, isDestructive, onClose }} />
      </form>
    </DialogShell>
  );
}
