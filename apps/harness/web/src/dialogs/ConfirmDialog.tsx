import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@nobs/ui-kit-web/alert-dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { useEffect, useRef } from "react";

import { intend } from "../link/store";
import type { Decision, Dialog, Listed } from "../link/types";

type Confirm = Extract<Dialog, { kind: "confirm" }>;

const LISTED = [
  "mt-1 max-h-58 shrink-0 divide-y divide-border overflow-y-auto rounded-lg border",
  "border-border text-sm",
].join(" ");

function Rows({ listed }: { listed: Listed[] }) {
  return (
    <ul className={LISTED}>
      {listed.map(({ title, folder, state }, at) => (
        <li className="flex gap-3 px-3 py-1" key={at}>
          <span className="min-w-0 flex-1 truncate">{folder ? `${title} — ${folder}` : title}</span>
          {state !== null && <span className="shrink-0 text-muted-foreground">{state}</span>}
        </li>
      ))}
    </ul>
  );
}

export function ConfirmDialog({ dialog }: { dialog: Confirm }) {
  const { number, title, about, sentences, listed, confirm, onlyThis, isDestructive } = dialog;
  const cancel = useRef<HTMLButtonElement>(null);

  useEffect(() => intend({ kind: "drawn", dialog: number }), [number]);

  const decide = (choice: Decision): void => intend({ kind: "decide", dialog: number, choice });

  return (
    <AlertDialog initialFocus={cancel} onCancel={() => decide("cancel")}>
      <AlertDialogHeader>
        <AlertDialogTitle>{title}</AlertDialogTitle>
        {about !== null && <p className="wrap-anywhere text-muted-foreground text-sm">{about}</p>}
        <AlertDialogDescription className={cn("space-y-1.5", about !== null && "text-foreground")}>
          {sentences.map((sentence) => (
            <p key={sentence}>{sentence}</p>
          ))}
        </AlertDialogDescription>
        {listed.length > 0 && <Rows listed={listed} />}
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button onClick={() => decide("cancel")} ref={cancel}>
          Cancel
        </Button>
        {onlyThis !== null && <Button onClick={() => decide("onlyThis")}>{onlyThis}</Button>}
        <Button
          onClick={() => decide("confirm")}
          variant={isDestructive ? "destructive" : "default"}
        >
          {confirm}
        </Button>
      </AlertDialogFooter>
    </AlertDialog>
  );
}
