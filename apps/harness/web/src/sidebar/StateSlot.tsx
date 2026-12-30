import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import {
  CircleAlertIcon,
  CircleCheckIcon,
  CircleDashedIcon,
  CircleHelpIcon,
  type LucideIcon,
  MessageSquareIcon,
  ShieldAlertIcon,
  Undo2Icon,
  XIcon,
} from "lucide-react";

import type { Mark, ThreadItem } from "../link/types";
import { remove, turnAside } from "./acts";
import { useAge } from "./age";
import { keyOfThread, setSpot } from "./cursor";

type Sign = { icon: LucideIcon; word: string; tip: string; color: string };

const FILLED = "fill-current [&>:not(:first-child)]:stroke-card";
const WAITS = "Waiting for you";

const ASIDE = [
  "pointer-events-none invisible absolute right-0",
  "group-hover/row:pointer-events-auto group-hover/row:visible",
].join(" ");

const STATE = [
  "flex h-5 min-w-3.5 shrink flex-wrap content-start justify-end gap-x-1 overflow-hidden",
  "text-small leading-5",
].join(" ");

export const STILL_ACTIVE = "Can be settled when its agent has finished.";

export const SIGNS: Record<Exclude<Mark, "none">, Sign> = {
  finished: {
    icon: CircleCheckIcon,
    word: "Finished",
    tip: "Finished",
    color: "text-[var(--success)]",
  },
  working: {
    icon: CircleDashedIcon,
    word: "Working",
    tip: "Working",
    color: "text-[var(--accent-brand)]",
  },
  held: {
    icon: MessageSquareIcon,
    word: "Message",
    tip: WAITS,
    color: "text-[var(--warning)]",
  },
  failed: {
    icon: CircleAlertIcon,
    word: "Failed",
    tip: "Failed",
    color: "text-destructive-foreground",
  },
  asking: {
    icon: CircleHelpIcon,
    word: "Question",
    tip: WAITS,
    color: "text-[var(--asking)]",
  },
  waiting: {
    icon: ShieldAlertIcon,
    word: "Permission",
    tip: WAITS,
    color: "text-[var(--warning)]",
  },
};

export function wordOf(mark: Mark): string | null {
  return mark === "none" ? null : SIGNS[mark].word;
}

export function MarkSign({ mark, hasWord }: { mark: Exclude<Mark, "none">; hasWord: boolean }) {
  const { icon: Icon, word, tip, color } = SIGNS[mark];
  const look = mark === "working" ? "animate-[spin_3s_linear_infinite]" : FILLED;

  return (
    <span className={cn(STATE, "font-medium", color)} data-tip={tip}>
      <span className="flex h-5 items-center">
        <Icon aria-hidden className={cn("size-3.5 shrink-0 motion-reduce:animate-none", look)} />
      </span>
      {hasWord && <span className="whitespace-nowrap">{word}</span>}
    </span>
  );
}

type AsideProps = {
  icon: LucideIcon;
  does: string;
  title: string;
  refused?: string | undefined;
  onPress: () => void;
};

function AsideButton({ icon: Icon, does, title, refused, onPress }: AsideProps) {
  return (
    <Button
      aria-disabled={refused !== undefined || undefined}
      aria-label={`${does} ${title}`}
      className={ASIDE}
      data-tip={refused ?? does}
      onClick={(event) => {
        event.stopPropagation();

        if (event.detail < 2 && refused === undefined) {
          onPress();
        }
      }}
      onMouseDown={(event) => event.preventDefault()}
      size="icon-xs"
      tabIndex={-1}
      variant="ghost-muted"
    >
      <Icon className="size-3.5" />
    </Button>
  );
}

function Aside({ thread }: { thread: ThreadItem }) {
  const { id, title, isDraft, placed } = thread;

  if (isDraft) {
    const discard = (): void => {
      setSpot(keyOfThread(id));
      remove(id);
    };

    return <AsideButton does="Discard draft" icon={XIcon} onPress={discard} title={title} />;
  }

  const turn = (): void => turnAside(thread);

  if (placed.isSettled) {
    return <AsideButton does="Bring back" icon={Undo2Icon} onPress={turn} title={title} />;
  }

  const refused = placed.canSettle ? undefined : STILL_ACTIVE;

  return (
    <AsideButton
      does="Settle"
      icon={CircleCheckIcon}
      onPress={turn}
      refused={refused}
      title={title}
    />
  );
}

function Quiet({ used, isDraft }: { used: number; isDraft: boolean }) {
  const age = useAge(used);

  return (
    <span className="text-muted-foreground text-small tabular-nums">{isDraft ? "Draft" : age}</span>
  );
}

type StateSlotProps = { thread: ThreadItem; isDragging: boolean };

export function StateSlot({ thread, isDragging }: StateSlotProps) {
  const { mark, used, isDraft } = thread;
  const state = "flex min-w-3.5 shrink justify-end";

  return (
    <span className="relative ml-auto flex h-5 min-w-5 shrink items-center justify-end">
      <span className={cn(state, !isDragging && "group-hover/row:invisible")}>
        {mark === "none" ? (
          <Quiet isDraft={isDraft} used={used} />
        ) : (
          <MarkSign hasWord mark={mark} />
        )}
      </span>
      {!isDragging && <Aside thread={thread} />}
    </span>
  );
}
