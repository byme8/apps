import { type ReactNode, useId } from "react";

import { cn } from "../cn";

export type FieldControl = {
  id: string;
  "aria-describedby": string | undefined;
  "aria-invalid": true | undefined;
};

type FieldProps = {
  children: (control: FieldControl) => ReactNode;
  className?: string;
  error?: string | null;
  hint?: ReactNode;
  isHintFirst?: boolean;
  isInline?: boolean;
  label: ReactNode;
};

type Words = { error: string | null; hint: ReactNode; id: string };

function controlOf({ error, hint, id }: Words): FieldControl {
  const told = [hint ? `${id}-hint` : null, error === null ? null : `${id}-error`];
  const describedBy = told.filter((part) => part !== null).join(" ");

  return {
    id,
    "aria-describedby": describedBy || undefined,
    "aria-invalid": error === null ? undefined : true,
  };
}

function Hint({ hint, id }: Pick<Words, "hint" | "id">) {
  return (
    hint && (
      <p className="text-muted-foreground text-xs" id={`${id}-hint`}>
        {hint}
      </p>
    )
  );
}

function Told({ error, hint, id }: Words) {
  return (
    <>
      <Hint hint={hint} id={id} />
      {error !== null && (
        <p className="text-destructive-foreground text-xs" id={`${id}-error`} role="alert">
          {error}
        </p>
      )}
    </>
  );
}

export function Field(props: FieldProps) {
  const { children, className, error = null, hint, isHintFirst = false } = props;
  const { isInline = false, label } = props;
  const words = { error, hint, id: useId() };
  const control = children(controlOf(words));

  if (isInline) {
    return (
      <div className={cn("flex items-start gap-2 text-sm", className)} data-slot="field">
        <span className="flex h-5 items-center">{control}</span>
        <div className="min-w-0 space-y-0.5">
          <label className="cursor-pointer" htmlFor={words.id}>
            {label}
          </label>
          <Told {...words} />
        </div>
      </div>
    );
  }

  return (
    <div className={cn("flex flex-col items-start gap-1.5 text-sm", className)} data-slot="field">
      <label className="font-medium" htmlFor={words.id}>
        {label}
      </label>
      {isHintFirst && <Hint hint={hint} id={words.id} />}
      {control}
      <Told {...words} hint={isHintFirst ? null : hint} />
    </div>
  );
}
