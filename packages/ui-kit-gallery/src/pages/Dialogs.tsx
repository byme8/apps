import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@nobs/ui-kit-web/alert-dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { Field } from "@nobs/ui-kit-web/field";
import { FormDialog } from "@nobs/ui-kit-web/form-dialog";
import { Input } from "@nobs/ui-kit-web/input";
import { PanelDialog } from "@nobs/ui-kit-web/panel-dialog";
import { useRef, useState } from "react";

import { Line, Shown } from "../Shown";

const SAVING_MS = 1500;

function AddMember({ onClose }: { onClose: () => void }) {
  const [email, setEmail] = useState("");
  const [isBusy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const add = (): void => {
    setBusy(true);
    setError(null);

    setTimeout(() => {
      setBusy(false);
      setError("The server did not answer. Try again.");
    }, SAVING_MS);
  };

  return (
    <FormDialog
      canConfirm={email !== ""}
      className="max-w-110"
      confirm={isBusy ? "Adding" : "Add member"}
      description="They can read every agent of this organization."
      error={error}
      isBusy={isBusy}
      onClose={onClose}
      onSubmit={add}
      title="Add a member"
    >
      <Field label="Email">
        {(control) => (
          <Input {...control} disabled={isBusy} onValueChange={setEmail} value={email} />
        )}
      </Field>
    </FormDialog>
  );
}

function Confirm({ onClose }: { onClose: () => void }) {
  const cancel = useRef<HTMLButtonElement>(null);

  return (
    <AlertDialog className="max-w-110" initialFocus={cancel} onCancel={onClose}>
      <AlertDialogHeader>
        <AlertDialogTitle>Remove Jo Park?</AlertDialogTitle>
        <AlertDialogDescription>They lose access at once.</AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button onClick={onClose} ref={cancel}>
          Cancel
        </Button>
        <Button onClick={onClose} variant="destructive">
          Remove
        </Button>
      </AlertDialogFooter>
    </AlertDialog>
  );
}

function Key({ onClose }: { onClose: () => void }) {
  return (
    <PanelDialog
      className="max-w-110"
      description="Copy it now. It is not shown again."
      onClose={onClose}
      title="The new key"
    >
      <code className="select-all rounded-md bg-muted px-2 py-1.5 text-sm">key-7f3a-91c2</code>
    </PanelDialog>
  );
}

export function Dialogs() {
  const [open, setOpen] = useState<"form" | "panel" | "alert" | null>(null);
  const close = (): void => setOpen(null);

  return (
    <>
      <Shown
        from="form-dialog"
        title="Form dialog: needs an address, busy for a moment, then an error"
      >
        <Line>
          <Button onClick={() => setOpen("form")} variant="default">
            Add member
          </Button>
        </Line>
      </Shown>
      <Shown from="panel-dialog" title="With a Close button only, or a footer of its own">
        <Line>
          <Button onClick={() => setOpen("panel")}>Show the key</Button>
        </Line>
      </Shown>
      <Shown from="alert-dialog" title="Confirmation">
        <Line>
          <Button onClick={() => setOpen("alert")}>Remove member</Button>
        </Line>
      </Shown>
      {open === "form" && <AddMember onClose={close} />}
      {open === "panel" && <Key onClose={close} />}
      {open === "alert" && <Confirm onClose={close} />}
    </>
  );
}
