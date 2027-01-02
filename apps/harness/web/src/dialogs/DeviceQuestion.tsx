import {
  AlertDialog,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@nobs/ui-kit-web/alert-dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { Checkbox } from "@nobs/ui-kit-web/checkbox";
import { useRef, useState } from "react";

import type { DeviceQuestion as Asked, Intent } from "../link/types";

type Intend = (intent: Intent) => void;
type AskedProps = { asked: Asked; intend: Intend };
type QuestionProps = { asked: Asked | null; intend: Intend };

function Question({ asked, intend }: AskedProps) {
  const [seesOurs, setSeesOurs] = useState(true);
  const refuse = useRef<HTMLButtonElement>(null);

  const answer = (letsIn: boolean): void => {
    intend({ kind: "device", question: asked.number, letsIn, seesOurs });
  };

  return (
    <AlertDialog initialFocus={refuse} onCancel={() => answer(false)}>
      <AlertDialogHeader>
        <AlertDialogTitle>Let this device in?</AlertDialogTitle>
        <p className="wrap-anywhere text-sm">{asked.name}</p>
        <p className="py-1 font-mono font-semibold text-2xl tabular-nums">{asked.digits}</p>
        <AlertDialogDescription className="space-y-1.5">
          <p>Let it in only if the device shows the same six digits.</p>
          <p>It can then run any command on this Mac.</p>
        </AlertDialogDescription>
        <label className="flex min-h-7 w-fit cursor-pointer items-center gap-2 text-sm">
          <Checkbox checked={seesOurs} onCheckedChange={setSeesOurs} />
          Can see this Mac's threads
        </label>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <Button onClick={() => answer(false)} ref={refuse}>
          Refuse
        </Button>
        <Button onClick={() => answer(true)} variant="default">
          Let in
        </Button>
      </AlertDialogFooter>
    </AlertDialog>
  );
}

export function DeviceQuestion({ asked, intend }: QuestionProps) {
  return asked && <Question asked={asked} intend={intend} key={asked.number} />;
}
