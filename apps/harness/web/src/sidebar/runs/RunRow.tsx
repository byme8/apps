import { cn } from "@nobs/ui-kit-web/cn";
import { BotIcon } from "lucide-react";

import type { RunItem } from "../../link/types";
import { type Among, amongOf, lookOf, ROW } from "../row";
import { MarkSign, wordOf } from "../StateSlot";
import { indentOf } from "../tree/Chevron";
import { keyOfRun } from "./key";
import { openRun } from "./open";

const LINE = "h-7 pe-2.5";

export function nameOfRun({ name, about, mark }: RunItem): string {
  return [name, "Sub-agent", about, wordOf(mark)].filter((word) => word !== null).join(", ");
}

type RunRowProps = Among & { item: RunItem; isCurrent: boolean; isOpen: boolean };

export function RunRow({ item, isCurrent, isOpen, ...among }: RunRowProps) {
  const { name, about, level, mark } = item;
  const key = keyOfRun(item);

  return (
    <div
      aria-label={nameOfRun(item)}
      aria-level={level + 2}
      aria-selected={isOpen}
      className={cn(ROW, LINE, "gap-1.5", lookOf({ isOpen, isFound: false, mark: "none" }))}
      data-row={key}
      data-tip={[name, "Sub-agent", about].filter((word) => word !== null).join(" · ")}
      id={key}
      onClick={({ detail }) => detail < 2 && openRun(item, true)}
      role="treeitem"
      style={{ paddingInlineStart: indentOf(level) }}
      tabIndex={isCurrent ? 0 : -1}
      {...amongOf(among)}
    >
      <BotIcon aria-hidden className="size-3.5 shrink-0 text-muted-foreground" />
      <span className="min-w-16 flex-1 truncate">{name}</span>
      {mark !== "none" && <MarkSign hasWord={mark !== "working"} mark={mark} />}
    </div>
  );
}
