import { cn } from "@nobs/ui-kit-web/cn";

import type { ThreadItem } from "../../link/types";
import { keyOfThread } from "../cursor";
import { type Among, amongOf, lookOf, press, ROW } from "../row";
import { StateSlot, wordOf } from "../StateSlot";

const TALL = "h-13 px-2.5";

function placesOf({ folder, groupName }: ThreadItem): string[] {
  return [folder, groupName].filter((name) => name !== null);
}

export function nameOfSettled(item: ThreadItem): string {
  const { title, agent, mark } = item;
  const word = wordOf(mark);

  return [title, agent, ...placesOf(item), ...(word === null ? [] : [word])].join(", ");
}

type SettledRowProps = Among & {
  item: ThreadItem;
  isCurrent: boolean;
  isFound: boolean;
  isOpen: boolean;
};

export function SettledRow({ item, isCurrent, isFound, isOpen, ...among }: SettledRowProps) {
  const { id, title, agent, mark, unavailable } = item;
  const isGone = unavailable !== null;
  const key = keyOfThread(id);

  return (
    <div
      aria-disabled={isGone || undefined}
      aria-label={nameOfSettled(item)}
      aria-level={1}
      aria-selected={isOpen}
      className={cn(ROW, TALL, lookOf({ isOpen, isFound, mark }), isGone && "opacity-64")}
      data-row={key}
      data-tip={[unavailable ?? title, agent, ...placesOf(item)].join(" · ")}
      id={key}
      onClick={({ detail }) => press(item, detail)}
      role="treeitem"
      tabIndex={isCurrent ? 0 : -1}
      {...amongOf(among)}
    >
      <span className="flex min-w-16 flex-1 flex-col">
        <span className="truncate">{title}</span>
        <span className="truncate font-normal text-muted-foreground text-small">
          {placesOf(item).join(" · ")}
        </span>
      </span>
      <StateSlot isDragging={false} thread={item} />
    </div>
  );
}
