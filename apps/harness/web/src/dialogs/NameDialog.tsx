import {
  AlertDialog,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@nobs/ui-kit-web/alert-dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { Input } from "@nobs/ui-kit-web/input";
import { type FormEvent, type RefObject, useId, useRef, useState } from "react";

import { intend } from "../link/store";
import type { Dialog } from "../link/types";

type Name = Extract<Dialog, { kind: "name" }>;

type NameFieldProps = {
  field: RefObject<HTMLInputElement | null>;
  name: string;
  onChange: (name: string) => void;
  problem: string | null;
};

function NameField({ field, name, onChange, problem }: NameFieldProps) {
  const id = useId();

  return (
    <>
      <label className="mt-1 text-muted-foreground text-small" htmlFor={id}>
        Name
      </label>
      <Input
        aria-describedby={problem === null ? undefined : `${id}-problem`}
        aria-invalid={problem !== null}
        autoComplete="off"
        id={id}
        onFocus={({ currentTarget }) => currentTarget.select()}
        onValueChange={onChange}
        ref={field}
        spellCheck={false}
        value={name}
      />
      {problem !== null && (
        <p className="text-destructive-foreground" id={`${id}-problem`} role="alert">
          {problem}
        </p>
      )}
    </>
  );
}

export function NameDialog({ dialog }: { dialog: Name }) {
  const { number, title, text, confirm } = dialog;
  const [name, setName] = useState(text);
  const [heeded, setHeeded] = useState<Name | null>(null);
  const field = useRef<HTMLInputElement>(null);

  const told = dialog === heeded ? null : dialog.problem;

  const change = (value: string): void => {
    setName(value);
    setHeeded(dialog);
  };

  const submit = (event: FormEvent): void => {
    event.preventDefault();
    setHeeded((last) => (name === text ? null : last));
    intend({ kind: "name", dialog: number, text: name });
    field.current?.focus();
  };

  const cancel = (): void => intend({ kind: "decide", dialog: number, choice: "cancel" });

  return (
    <AlertDialog className="max-w-110" initialFocus={field} onCancel={cancel}>
      <form className="contents" onSubmit={submit}>
        <AlertDialogHeader>
          <AlertDialogTitle>{title}</AlertDialogTitle>
          <NameField field={field} name={name} onChange={change} problem={told} />
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button onClick={cancel}>Cancel</Button>
          <Button type="submit" variant="default">
            {confirm}
          </Button>
        </AlertDialogFooter>
      </form>
    </AlertDialog>
  );
}
