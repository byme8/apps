import { Button } from "@nobs/ui-kit-web/button";
import { Input } from "@nobs/ui-kit-web/input";
import { type FormEvent, useState } from "react";

import { useSeen } from "../../link/store";
import { sameName } from "../../panel/open";
import { LONGEST_NAME } from "./firstLine";

type FieldProps = {
  id: string;
  name: string;
  problem: string | null;
  onChange: (name: string) => void;
};

function Field({ id, name, problem, onChange }: FieldProps) {
  return (
    <Input
      aria-describedby={problem === null ? undefined : `${id}-problem`}
      aria-invalid={problem !== null}
      autoComplete="off"
      id={id}
      maxLength={LONGEST_NAME}
      onFocus={({ currentTarget }) => currentTarget.select()}
      onValueChange={onChange}
      spellCheck={false}
      value={name}
    />
  );
}

function useNaming(entry: number, first: string) {
  const [name, setName] = useState(first);
  const [isSent, setSent] = useState(false);
  const pins = useSeen(({ details }) => details?.pins);
  const others = pins?.filter((pin) => pin.entry !== entry);
  const taken = others?.find((pin) => sameName(pin.name) === sameName(name));
  const problem = isSent && taken ? `A ${taken.kind} has that name.` : null;

  const change = (value: string): void => {
    setName(value);
    setSent(false);
  };

  return { name, change, problem, isFree: !taken, send: () => setSent(true) };
}

type NameFieldProps = {
  id: string;
  entry: number;
  first: string;
  onName: (name: string) => void;
};

export function NameField({ id, entry, first, onName }: NameFieldProps) {
  const { name, change, problem, isFree, send } = useNaming(entry, first);
  const isEmpty = name.trim() === "";

  const submit = (event: FormEvent): void => {
    event.preventDefault();

    if (!isEmpty) {
      send();
    }

    if (!isEmpty && isFree) {
      onName(name);
    }
  };

  return (
    <form className="flex flex-col gap-1.5 p-3" onSubmit={submit}>
      <label className="text-muted-foreground text-small" htmlFor={id}>
        Name of the note
      </label>
      <div className="flex items-center gap-2">
        <Field id={id} name={name} onChange={change} problem={problem} />
        <Button disabled={isEmpty} type="submit" variant="default">
          Pin
        </Button>
      </div>
      {problem !== null && (
        <p className="text-destructive-foreground text-small" id={`${id}-problem`} role="alert">
          {problem}
        </p>
      )}
    </form>
  );
}
