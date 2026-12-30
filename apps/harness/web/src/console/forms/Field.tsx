import { cn } from "@nobs/ui-kit-web/cn";
import { Input } from "@nobs/ui-kit-web/input";
import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { Textarea } from "@nobs/ui-kit-web/textarea";
import { type ComponentProps, type KeyboardEvent, type ReactNode, useId } from "react";

import { SMALL } from "../../settings/layout";
import { bringIn } from "../places";

type FieldProps = {
  isLong?: boolean;
  label: string;
  onEnter?: () => void;
  onText: (text: string) => void;
  text: string;
};

export function Field({ isLong = false, label, onEnter, onText, text }: FieldProps) {
  const id = useId();

  const press = ({ key, nativeEvent }: KeyboardEvent): void => {
    if (key === "Enter" && !isOfInputMethod(nativeEvent)) {
      onEnter?.();
    }
  };

  return (
    <div className="scroll-my-2 space-y-1" data-field="">
      <label className={cn(SMALL, "block")} htmlFor={id}>
        {label}
      </label>
      {isLong ? (
        <Textarea id={id} onChange={({ target }) => onText(target.value)} value={text} />
      ) : (
        <Input id={id} onKeyDown={press} onValueChange={(typed) => onText(typed)} value={text} />
      )}
    </div>
  );
}

type FrameProps = Omit<ComponentProps<"div">, "title"> & {
  onClose: () => void;
  title: string;
};

export function FormFrame({ children, onClose, title, ...rest }: FrameProps) {
  const press = (event: KeyboardEvent): void => {
    if (event.key === "Escape" && !isOfInputMethod(event.nativeEvent)) {
      event.stopPropagation();
      onClose();
    }
  };

  return (
    <div
      aria-label={title}
      className="space-y-2.5 px-4 py-3"
      data-form=""
      onKeyDown={press}
      role="group"
      {...rest}
    >
      <h3 className="font-medium text-sm">{title}</h3>
      {children}
    </div>
  );
}

export function FormProblem({ problem }: { problem: string | null }) {
  return (
    problem !== null && (
      <p
        className="readable scroll-my-2 text-destructive-foreground text-xs"
        ref={bringIn}
        role="alert"
      >
        {problem}
      </p>
    )
  );
}

export function FormActions({ children }: { children: ReactNode }) {
  return <div className="flex justify-end gap-2">{children}</div>;
}
