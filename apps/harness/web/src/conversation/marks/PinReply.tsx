import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { focusOn } from "@nobs/ui-kit-web/place";
import { PickingPopover } from "@nobs/ui-kit-web/popover";
import { PinIcon } from "lucide-react";
import { type ComponentProps, useId, useRef } from "react";

import { useScope, useSeen } from "../../link/store";
import type { PinnedItem } from "../../link/types";
import { pinNote, unpin } from "../../panel/open";
import { firstLine } from "./firstLine";
import { NameField } from "./NameField";
import { useNamingOf } from "./naming";

const ON_HOVER = [
  "w-6.5 p-0 opacity-0 group-hover/reply:opacity-100 focus-visible:opacity-100",
  "aria-expanded:opacity-100 pointer-coarse:opacity-100",
].join(" ");

type PinReplyProps = { entry: number; text: string };

type ControlProps = ComponentProps<"button"> & { pinned: PinnedItem | undefined };

function Control({ pinned, ...button }: ControlProps) {
  return (
    <Button
      {...button}
      aria-haspopup={pinned ? false : "dialog"}
      aria-label={pinned ? `Pinned as ${pinned.name}. Unpin` : "Pin the response"}
      className={cn("h-6.5 gap-1 sm:h-6.5", pinned ? "px-1.5" : ON_HOVER)}
      data-tip={pinned ? `Pinned as ${pinned.name}\nPress to unpin` : "Pin the response"}
      variant="ghost"
    >
      <PinIcon aria-hidden className={cn("size-3.5", pinned && "fill-current")} />
      {pinned && <span className="font-normal text-muted-foreground text-small">Pinned</span>}
    </Button>
  );
}

function PinOpen({ entry, text }: PinReplyProps) {
  const pinned = useSeen(({ details }) => details?.pins.find((pin) => pin.entry === entry));
  const [isNaming, setNaming] = useNamingOf(entry);
  const place = useRef<HTMLSpanElement>(null);
  const field = useId();

  if (pinned && isNaming) {
    setNaming(false);
  }

  const press = (isOpen: boolean): void => {
    if (pinned && isOpen) {
      unpin(pinned.name, entry);
    } else {
      setNaming(isOpen);
    }
  };

  return (
    <span className="inline-flex" ref={place}>
      <PickingPopover
        align="start"
        className="w-80 max-w-[calc(100vw-16px)]"
        firstFocus={field}
        isOpen={isNaming}
        label="Pin the response"
        onGone={() => focusOn(place.current?.querySelector("button"))}
        onOpen={press}
        trigger={<Control pinned={pinned} />}
      >
        <NameField
          entry={entry}
          first={firstLine(text)}
          id={field}
          onName={(name) => pinNote(entry, name)}
        />
      </PickingPopover>
    </span>
  );
}

export function PinReply({ entry, text }: PinReplyProps) {
  const isInSubAgent = useScope()?.subAgent != null;

  return isInSubAgent || text.trim() === "" ? null : <PinOpen entry={entry} text={text} />;
}
