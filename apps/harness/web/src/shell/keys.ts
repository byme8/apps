import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";
import { hasPopup } from "@nobs/ui-kit-web/place";
import { isMac } from "@nobs/ui-kit-web/platform";

import { intend, useSeen } from "../link/store";
import type { Walk } from "../link/types";
import {
  closeOver,
  goOnAfterSwitch,
  goToMessage,
  isAnyOver,
  isSidebarHidden,
  openOver,
  useOver,
} from "./over";
import { focusList, isInSidebar } from "./places";

const PROVIDED = ["details", "terminal", "settings", "settle", "usage"] as const;

type Provided = (typeof PROVIDED)[number];

export type Act = Walk | "new" | "threads" | "quit" | Provided;

type Pressed = Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;

const WALKS: Record<string, Walk> = { Tab: "earlier", PageDown: "next", PageUp: "previous" };
const LETTERS = { n: "new", b: "threads", q: "quit", r: "reload", u: "usage" } as const;
const SHIFTED = { b: "details", s: "settle", r: "reload" } as const;
const TYPED_IN_LATIN = /^[ -~]$/;

const provided = new Map<Provided, () => void>();

function letterOf({ key, code }: Pressed): string {
  return TYPED_IN_LATIN.test(key) ? key.toLowerCase() : code.replace("Key", "").toLowerCase();
}

function byControl({ key, code }: Pressed): Act | null {
  return key === "`" || code === "Backquote" ? "terminal" : (WALKS[key] ?? null);
}

function byCommand(pressed: Pressed): Act | "reload" | null {
  if (pressed.key === "," && !pressed.shiftKey) {
    return "settings";
  }

  const letters: Record<string, Act | "reload"> = pressed.shiftKey ? SHIFTED : LETTERS;

  return letters[letterOf(pressed)] ?? null;
}

export function actOf(pressed: Pressed, mac = isMac): Act | "reload" | null {
  const { altKey, ctrlKey, metaKey, shiftKey } = pressed;
  const isCommand = mac ? metaKey && !ctrlKey : ctrlKey && !metaKey;

  if (altKey) {
    return null;
  }

  const walk = ctrlKey && !metaKey && !shiftKey ? byControl(pressed) : null;

  return walk ?? (isCommand ? byCommand(pressed) : null);
}

export function provide(name: Provided, run: () => void): () => void {
  provided.set(name, run);

  return () => {
    if (provided.get(name) === run) {
      provided.delete(name);
    }
  };
}

function isProvided(name: Act | "reload"): name is Provided {
  return PROVIDED.some((provided) => provided === name);
}

export function startThread(folder: string | null): void {
  intend({ kind: "new", folder });
  goOnAfterSwitch();
  goToMessage();
}

export function addFolder(): void {
  intend({ kind: "addFolder" });
  goOnAfterSwitch();
}

function toThreadsAndBack(): void {
  if (useOver.getState().isOver) {
    closeOver();
  } else if (isSidebarHidden()) {
    openOver();
  } else if (isInSidebar()) {
    goToMessage();
  } else {
    focusList();
  }
}

export function act(name: Act): void {
  const { dialog, isListed, newTask } = useSeen.getState();

  if (name === "quit") {
    intend({ kind: "quit" });
  } else if (dialog || newTask || hasPopup()) {
    return;
  } else if (isProvided(name)) {
    provided.get(name)?.();
  } else if (name === "threads") {
    toThreadsAndBack();
  } else if (name !== "new") {
    intend({ kind: "walk", to: name });
    goOnAfterSwitch(!isInSidebar());
  } else if (isListed) {
    startThread(null);
  }
}

function isLeftAlone(event: KeyboardEvent, name: Act | "reload" | null): boolean {
  const { target, metaKey } = event;
  const isInShell = target instanceof Element && target.closest("[data-shell]") !== null;
  const isUnknown = name !== null && isProvided(name) && !provided.has(name);

  return isUnknown || (isInShell && !metaKey && name !== "terminal");
}

function press(event: KeyboardEvent): void {
  const name = actOf(event);

  if (isLeftAlone(event, name)) {
    return;
  }

  if (name) {
    event.preventDefault();
    event.stopPropagation();

    if (name !== "reload" && (!event.repeat || name === "next" || name === "previous")) {
      act(name);
    }
  } else if (event.key === "Escape" && !isOfInputMethod(event) && isAnyOver()) {
    if (!useSeen.getState().dialog && !hasPopup()) {
      event.preventDefault();
      closeOver();
    }
  }
}

export function follow(): void {
  document.addEventListener("keydown", press, true);
  document.addEventListener("contextmenu", (event) => event.preventDefault());
}
