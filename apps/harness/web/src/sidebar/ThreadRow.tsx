import { cn } from "@nobs/ui-kit-web/cn";

import type { ThreadItem } from "../link/types";
import { keyOfThread } from "./cursor";
import { useDrag } from "./drag/useDrag";
import { type Among, amongOf, lookOf, press, ROW } from "./row";
import { StateSlot, wordOf } from "./StateSlot";
import { Chevron, indentOf } from "./tree/Chevron";

const LINE = "h-9 pe-2.5";

export function nameOf(thread: ThreadItem): string {
  const { title, agent, folder, isDraft, mark, placed } = thread;
  const folded = placed.isFolded ? `folded, ${placed.below} below` : null;
  const words = [title, agent, folder, folded, isDraft ? "Draft" : null, wordOf(mark)];

  return words.filter((word) => word !== null).join(", ");
}

function tipOf({ title, agent, folder, unavailable }: ThreadItem): string {
  return [unavailable ?? title, agent, folder].filter((word) => word !== null).join(" · ");
}

type ThreadRowProps = Among & {
  item: ThreadItem;
  isCurrent: boolean;
  isFound: boolean;
  isOpen: boolean;
};

export function ThreadRow({ item, isCurrent, isFound, isOpen, ...among }: ThreadRowProps) {
  const { id, level, mark, placed, title, unavailable } = item;
  const key = keyOfThread(id);
  const { isDragging, landing, listeners, setRow } = useDrag(key);
  const gone = unavailable === null ? "" : "opacity-64";

  return (
    <div
      aria-disabled={unavailable !== null || undefined}
      aria-expanded={placed.below > 0 ? !placed.isFolded : undefined}
      aria-label={nameOf(item)}
      aria-level={level + 2}
      aria-selected={isOpen}
      className={cn(ROW, LINE, lookOf({ isOpen, isFound, mark }), gone, landing)}
      data-row={key}
      data-tip={isDragging ? undefined : tipOf(item)}
      id={key}
      onClick={({ detail }) => press(item, detail)}
      ref={setRow}
      role="treeitem"
      style={{ paddingInlineStart: indentOf(level) }}
      tabIndex={isCurrent ? 0 : -1}
      {...amongOf(among)}
      {...listeners}
    >
      <Chevron thread={item} />
      <span className="min-w-16 flex-1 truncate">{title}</span>
      <StateSlot isDragging={isDragging} thread={item} />
    </div>
  );
}
