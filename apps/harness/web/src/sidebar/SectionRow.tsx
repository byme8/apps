import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { ChevronDownIcon, FolderIcon, PlusIcon } from "lucide-react";

import type { ListItem, Mark } from "../link/types";
import { startThread } from "../shell/keys";
import { toggle } from "./acts";
import { useDrag } from "./drag/useDrag";
import { type Among, amongOf } from "./row";
import { MarkSign, wordOf } from "./StateSlot";

export type SectionItem = Extract<ListItem, { kind: "section" }>;

type Head = { name: string; tip: string; count: number; isCollapsed: boolean; mark: Mark };

const ROW = [
  "group/section relative flex h-8 w-full cursor-pointer items-center gap-2.5",
  "rounded-[var(--control-radius)] px-2.5 text-left outline-none",
  "hover:bg-[var(--control-hover)] focus-visible:ring-2 focus-visible:ring-ring",
  "focus-visible:ring-inset",
].join(" ");

const PLUS = [
  "absolute right-0 opacity-0 group-hover/section:pointer-events-auto",
  "group-hover/section:opacity-100 pointer-events-none",
].join(" ");

const EMPTY = "flex h-7 items-center ps-9 text-muted-foreground text-sm";

function nameOf({ name, count, isCollapsed, mark }: Head): string {
  const words = [name, String(count), isCollapsed ? wordOf(mark) : null];

  return words.filter((word) => word !== null).join(", ");
}

function NewHere({ name, onNew }: { name: string; onNew: () => void }) {
  const does = `New thread in ${name}`;

  return (
    <Button
      aria-label={does}
      className={PLUS}
      data-tip={does}
      onClick={(event) => {
        event.stopPropagation();

        if (event.detail < 2) {
          onNew();
        }
      }}
      size="icon-xs"
      tabIndex={-1}
      variant="ghost-muted"
    >
      <PlusIcon className="size-3.5" />
    </Button>
  );
}

type EndProps = { head: Head; isDragging: boolean; onNew: () => void };

function End({ head: { name, count, isCollapsed }, isDragging, onNew }: EndProps) {
  const number = cn("text-muted-foreground text-small", {
    "group-hover/section:invisible": !isDragging,
  });

  return (
    <>
      <span className="relative flex h-5 min-w-5 shrink-0 items-center justify-end">
        {isCollapsed && <span className={number}>{count}</span>}
        {!isDragging && <NewHere name={name} onNew={onNew} />}
      </span>
      <ChevronDownIcon
        aria-hidden
        className={cn(
          "size-3 shrink-0 text-muted-foreground transition-transform",
          isCollapsed && "-rotate-90",
        )}
      />
    </>
  );
}

type HeadRowProps = Among & { id: string; isCurrent: boolean; head: Head; onNew: () => void };

export function HeadRow({ id, isCurrent, head, onNew, ...among }: HeadRowProps) {
  const { name, tip, count, isCollapsed, mark } = head;
  const { isDragging, landing, listeners, setRow } = useDrag(id);

  return (
    <>
      <div
        aria-expanded={!isCollapsed}
        aria-label={nameOf(head)}
        aria-level={1}
        className={cn(ROW, landing)}
        data-row={id}
        data-tip={isDragging ? undefined : tip}
        onClick={({ detail }) => detail < 2 && toggle(id)}
        ref={setRow}
        role="treeitem"
        tabIndex={isCurrent ? 0 : -1}
        {...amongOf(among)}
        {...listeners}
      >
        <FolderIcon aria-hidden className="size-4 shrink-0 text-muted-foreground" />
        <span className="min-w-0 flex-1 truncate font-medium text-foreground/90 text-sm">
          {name}
        </span>
        {isCollapsed && mark !== "none" && <MarkSign hasWord={false} mark={mark} />}
        <End head={head} isDragging={isDragging} onNew={onNew} />
      </div>
      {!isCollapsed && count === 0 && (
        <p className={cn(EMPTY, isDragging && "opacity-40")}>No threads</p>
      )}
    </>
  );
}

type SectionRowProps = Among & { id: string; isCurrent: boolean; item: SectionItem };

export function SectionRow({ item, ...row }: SectionRowProps) {
  const { name, tooltip, folder, count, isCollapsed, mark } = item;
  const head = { name, tip: tooltip ?? name, count, isCollapsed, mark };

  return <HeadRow head={head} onNew={() => startThread(folder)} {...row} />;
}
