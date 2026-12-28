import type { Kind } from "../link/types";

export type Part = "scenarios" | "act" | "running" | "log";

let last: Element | null = null;
let isByKey = false;

function focusOn(selector: string): void {
  document.querySelector<HTMLElement>(selector)?.focus({ preventScroll: true });
}

export function focusReply(): void {
  focusOn("[data-reply]");
}

export function focusKind(kind: Kind): void {
  focusOn(`[data-kind="${kind}"]`);
}

export function focusSave(): void {
  focusOn("[data-save]");
}

export function bringIn(place: Element | null | undefined): void {
  const room = place?.closest("[data-page]")?.clientHeight ?? 0;
  const isHigher = (place?.getBoundingClientRect().height ?? 0) > room;

  place?.scrollIntoView({ block: isHigher ? "start" : "nearest" });
}

export function partOf(part: Part): Element | null {
  return document.querySelector(`[data-part="${part}"]`);
}

export function startTyping(part: Part): void {
  const form = partOf(part)?.querySelector("[data-form]");
  const field = form?.querySelector<HTMLInputElement | HTMLTextAreaElement>("input, textarea");

  bringIn(partOf(part));

  if (field) {
    field.focus({ preventScroll: true });
    field.setSelectionRange(field.value.length, field.value.length);
    bringIn(field.closest("[data-field]"));
  }
}

export function focusForm(part: Part): void {
  if (document.activeElement === document.body) {
    startTyping(part);
  }
}

export function followFocus(): void {
  document.addEventListener("focusin", ({ target }) => {
    last = target instanceof Element ? target : null;

    if (isByKey && last?.closest("[data-page]")) {
      const place = last.closest("[data-field]") ?? last;

      requestAnimationFrame(() => bringIn(place));
    }
  });

  document.addEventListener("keydown", () => (isByKey = true), true);

  document.addEventListener(
    "pointerdown",
    () => {
      last = null;
      isByKey = false;
    },
    true,
  );
}

export function saveLostFocus(): void {
  if (last && !last.isConnected && document.activeElement === document.body) {
    last = null;
    focusReply();
  }
}
