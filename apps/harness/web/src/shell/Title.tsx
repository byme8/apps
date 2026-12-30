import type { Point } from "@nobs/ui-kit-web/menu";
import { isMenuKey } from "@nobs/ui-kit-web/place";
import { ChevronDownIcon } from "lucide-react";
import { type KeyboardEvent, type MouseEvent, useEffect, useRef, useState } from "react";

import { intend } from "../link/store";
import type { Head } from "../link/types";
import { ThreadMenu } from "../sidebar/ThreadMenu";
import { hasJustDragged } from "./drag";

const DOUBLE_CLICK_MS = 250;
const MENU_GAP = 4;

const TITLE = [
  "group/title inline-flex h-7 min-w-0 max-w-full cursor-pointer items-center gap-1 rounded-md",
  "px-1.5 text-left font-medium text-sm outline-none hover:bg-accent",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset aria-expanded:bg-accent",
].join(" ");

const CARET = [
  "size-3.5 shrink-0 text-muted-foreground opacity-0 transition-opacity",
  "group-hover/title:opacity-100 group-focus-visible/title:opacity-100",
  "group-aria-expanded/title:opacity-100",
].join(" ");

function useTitleMenu() {
  const [at, setAt] = useState<Point | null>(null);
  const button = useRef<HTMLButtonElement>(null);
  const waiting = useRef<ReturnType<typeof setTimeout>>(undefined);
  const forget = (): void => clearTimeout(waiting.current);

  useEffect(() => () => clearTimeout(waiting.current), []);

  const open = (): void => {
    const place = button.current?.getBoundingClientRect();

    forget();
    setAt(place ? { x: place.left, y: place.bottom + MENU_GAP } : null);
  };

  const openLater = (): void => {
    forget();
    waiting.current = setTimeout(open, DOUBLE_CLICK_MS);
  };

  return { at, button, close: () => setAt(null), forget, open, openLater };
}

function useTitleActs(thread: number) {
  const { at, button, close, forget, open, openLater } = useTitleMenu();
  const wasOpen = useRef(false);

  const rename = (): void => {
    forget();
    close();
    intend({ kind: "rename", thread });
  };

  const onClick = ({ detail }: MouseEvent): void => {
    if (detail === 0) {
      open();
    } else if (detail === 2) {
      rename();
    } else if (detail === 1 && !hasJustDragged() && !wasOpen.current) {
      openLater();
    }
  };

  const onKeyDown = (event: KeyboardEvent): void => {
    if (isMenuKey(event) || event.key === "F2") {
      event.preventDefault();
      (event.key === "F2" ? rename : open)();
    }
  };

  const onPointerDownCapture = (): void => {
    wasOpen.current = at !== null;
  };

  const acts = { onClick, onContextMenu: open, onKeyDown, onPointerDownCapture };

  return { acts, at, button, close };
}

export function Title({ head }: { head: Head }) {
  const { title, path, thread } = head;
  const { acts, at, button, close } = useTitleActs(thread);

  return (
    <h1 aria-label={title} className="flex min-w-0">
      <button
        aria-expanded={at !== null}
        aria-haspopup="menu"
        aria-label={`Actions for “${title}”`}
        className={TITLE}
        data-drags=""
        data-tip={at ? undefined : `${title} — ${path}`}
        data-tip-side="bottom"
        ref={button}
        type="button"
        {...acts}
      >
        <span className="min-w-0 truncate">{title}</span>
        <ChevronDownIcon aria-hidden className={CARET} />
      </button>
      {at && <ThreadMenu at={at} isModal={false} onClose={close} thread={head} />}
    </h1>
  );
}
