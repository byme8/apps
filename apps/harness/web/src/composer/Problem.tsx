import { Button } from "@nobs/ui-kit-web/button";
import { CircleAlertIcon } from "lucide-react";
import type { MouseEvent } from "react";

import { intend, intendHere, useSeen } from "../link/store";
import type { Piece, Trouble } from "../link/types";
import { focusFieldAfterKey, keepFocus } from "../requests/focus";

const CARD = [
  "readable flex min-h-0 flex-col gap-2 rounded-card border px-3.5 py-3 text-[14px]/5",
  "border-[color-mix(in_srgb,var(--destructive)_32%,transparent)]",
  "bg-[color-mix(in_srgb,var(--destructive)_4%,var(--background))]",
].join(" ");

const TITLE = [
  "min-w-0 flex-1 break-words font-medium",
  "text-[color-mix(in_srgb,var(--destructive-foreground)_80%,transparent)]",
].join(" ");

const STDERR = "whitespace-pre-wrap break-words font-mono text-muted-foreground text-small";

function Words({ pieces }: { pieces: Piece[] }) {
  return pieces.map(({ text, isCode }, at) => {
    return isCode ? (
      <code className="font-mono" key={at}>
        {text}
      </code>
    ) : (
      <span key={at}>{text}</span>
    );
  });
}

function Help({ name, asks }: { name: string; asks: "retry" | "remove" }) {
  const ask = (event: MouseEvent): void => {
    intendHere((thread) => ({ kind: asks, thread }));

    if (asks === "retry") {
      focusFieldAfterKey(event);
    }
  };

  return (
    <Button
      onClick={ask}
      onMouseDown={keepFocus}
      tabIndex={0}
      variant={asks === "retry" ? "default" : "outline"}
    >
      {name}
    </Button>
  );
}

export function Problem({ trouble }: { trouble: Trouble }) {
  const { title, detail, stderr, helps } = trouble;
  const isMain = useSeen(({ scope, apparatus }) => scope?.thread === apparatus.main);

  return (
    <div className="column mt-2 flex min-h-0 shrink flex-col pb-3">
      <div className={CARD} role="alert">
        <div className="min-h-0 space-y-2 overflow-y-auto">
          <div className="flex items-start gap-2">
            <CircleAlertIcon
              aria-hidden
              className="mt-0.5 size-4 shrink-0 text-destructive-foreground"
            />
            <p className={TITLE}>
              <Words pieces={title} />
            </p>
          </div>
          {detail.length > 0 && (
            <p className="whitespace-pre-wrap break-words">
              <Words pieces={detail} />
            </p>
          )}
          {stderr !== "" && <p className={STDERR}>{stderr}</p>}
        </div>
        <div className="flex shrink-0 gap-2">
          <Help asks="retry" name="Retry" />
          {helps.includes("remove") && !isMain && <Help asks="remove" name="Remove" />}
          {helps.includes("settings") && (
            <Button onClick={() => intend({ kind: "openSettings" })} tabIndex={0} variant="outline">
              Open Settings
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}
