import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { PinIcon } from "lucide-react";

import { useScope, useSeen } from "../link/store";
import { pin, unpin } from "../panel/open";

type PinButtonProps = { entry: number; className?: string };

export function PinButton({ entry, className }: PinButtonProps) {
  const isInSubAgent = useScope()?.subAgent != null;
  const pinned = useSeen(({ details }) => details?.pins.find((page) => page.entry === entry));

  if (isInSubAgent) {
    return null;
  }

  return (
    <Button
      className={cn("rounded-full before:rounded-full dark:bg-popover", className)}
      data-tip={pinned ? "Unpin" : "Keep at hand in the thread details"}
      onClick={() => (pinned ? unpin(pinned.name) : pin(entry))}
    >
      <PinIcon aria-hidden className={cn("size-3.5", pinned && "fill-current")} />
      {pinned ? "Pinned" : "Pin"}
    </Button>
  );
}
