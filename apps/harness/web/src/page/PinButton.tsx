import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { PinIcon } from "lucide-react";
import { useState } from "react";

import { useScope, useSeen } from "../link/store";
import { pin, sameName, unpin } from "../panel/open";

export const OVER = "rounded-full before:rounded-full dark:bg-popover";

type PinButtonProps = { entry: number; title: string; className?: string };

export function PinButton({ entry, title, className }: PinButtonProps) {
  const isInSubAgent = useScope()?.subAgent != null;
  const pinned = useSeen(({ details }) => details?.pins.find((one) => one.entry === entry));
  const [isRefused, setRefused] = useState(false);

  const isOfNote = useSeen(({ details }) =>
    details?.pins.some(({ kind, name }) => kind === "note" && sameName(name) === sameName(title)),
  );

  if (isInSubAgent) {
    return null;
  }

  const press = (): void => {
    if (pinned) {
      unpin(pinned.name, entry);
    } else if (isOfNote) {
      setRefused(true);
    } else {
      setRefused(false);
      pin(entry);
    }
  };

  const offered = isRefused && isOfNote ? "A note has that name." : "Pin";

  return (
    <Button
      className={cn(OVER, className)}
      data-tip={pinned ? "Unpin" : "Keep at hand in the thread details"}
      onClick={press}
    >
      <PinIcon aria-hidden className={cn("size-3.5", pinned && "fill-current")} />
      <span aria-live="polite">{pinned ? "Pinned" : offered}</span>
    </Button>
  );
}
