import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { focusOn } from "@nobs/ui-kit-web/place";
import { AppWindowIcon, PinOffIcon, StickyNoteIcon } from "lucide-react";

import type { PinnedItem } from "../../link/types";
import { showPin, unpin } from "../../panel/open";
import { useAge } from "../../sidebar/age";
import { leaveOver } from "../card";
import { ASIDE, NAME, PRESSED, ROW } from "../rows";

function leave(button: HTMLElement): void {
  const row = button.closest("li");
  const beside = row?.nextElementSibling ?? row?.previousElementSibling;

  if (button === document.activeElement) {
    focusOn(beside?.querySelector<HTMLElement>("[data-pin]") ?? button.closest("aside"));
  }
}

const KINDS = {
  page: { word: "Page", Icon: AppWindowIcon },
  note: { word: "Note", Icon: StickyNoteIcon },
};

function Unpin({ name }: { name: string }) {
  return (
    <Button
      aria-label={`Unpin ${name}`}
      className="size-6 sm:size-6"
      data-tip="Unpin"
      onClick={({ currentTarget }) => {
        leave(currentTarget);
        unpin(name, null);
      }}
      size="icon-sm"
      variant="ghost-muted"
    >
      <PinOffIcon className="size-3.5" />
    </Button>
  );
}

export function PinRow({ pin }: { pin: PinnedItem }) {
  const { kind, name, updated } = pin;
  const { word, Icon } = KINDS[kind];
  const age = useAge(updated);
  const told = age === "now" ? "updated now" : `updated ${age} ago`;

  return (
    <li className={cn(ROW, "gap-0.5 px-0 pr-1")}>
      <button
        aria-label={`${word} ${name}, ${told}`}
        className={cn(ROW, PRESSED, "w-auto flex-1")}
        data-pin={name}
        data-tip={`${name}\n${word}, ${told}`}
        data-tip-side="left"
        onClick={({ currentTarget }) => {
          const hasFocus = currentTarget === document.activeElement;

          leaveOver();
          showPin(pin, hasFocus);
        }}
        type="button"
      >
        <Icon aria-hidden />
        <span className={NAME}>{name}</span>
        <span className={cn(ASIDE, "tabular-nums")}>{age}</span>
      </button>
      <Unpin name={name} />
    </li>
  );
}
