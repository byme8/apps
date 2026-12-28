import { isTypedIn } from "../requests/focus";

export type Span = { start: number; end: number };

const SETTLE_MS = 0;

const settled = new Set<() => void>();
let field: HTMLTextAreaElement | null = null;
let isByScript = false;
let isComposing = false;

function begin(): void {
  isComposing = true;
}

function end(): void {
  isComposing = false;

  setTimeout(() => {
    for (const run of settled) {
      run();
    }
  }, SETTLE_MS);
}

export function onceComposed(run: () => void): () => void {
  settled.add(run);

  return () => {
    settled.delete(run);
  };
}

export function heldField(): HTMLTextAreaElement | null {
  return field;
}

export function isBeingComposed(): boolean {
  return isComposing;
}

export function isWrittenByScript(): boolean {
  return isByScript;
}

export function heldCaret(): Span | null {
  return field && { start: field.selectionStart, end: field.selectionEnd };
}

export function putCaret(at: Span | null): void {
  if (at) {
    field?.setSelectionRange(at.start, at.end);
  }
}

export function holdField(held: HTMLTextAreaElement | null): void {
  field?.removeEventListener("compositionstart", begin);
  field?.removeEventListener("compositionend", end);
  held?.addEventListener("compositionstart", begin);
  held?.addEventListener("compositionend", end);
  field = held;
  isComposing = false;
}

export function fill(text: string): void {
  if (field) {
    field.value = text;
    field.setSelectionRange(text.length, text.length);
  }
}

function canLendFocus(from: Element | null): boolean {
  const isElsewhere = isTypedIn(from) || from instanceof HTMLIFrameElement;

  return !isElsewhere && (getSelection()?.isCollapsed ?? true);
}

function command(held: HTMLTextAreaElement, { start, end: to }: Span, text: string): void {
  held.setSelectionRange(start, to);

  if (text !== "") {
    document.execCommand("insertText", false, text);
  } else if (start !== to) {
    document.execCommand("delete");
  }
}

function giveBack(held: HTMLTextAreaElement, from: Element | null): void {
  if (from instanceof HTMLElement && from !== document.body) {
    from.focus({ preventScroll: true });
  } else {
    held.blur();
  }
}

function write(held: HTMLTextAreaElement, span: Span, text: string): void {
  const from = document.activeElement;

  if (from === held) {
    command(held, span, text);
  } else if (canLendFocus(from)) {
    held.focus({ preventScroll: true });

    if (document.activeElement === held) {
      command(held, span, text);
      giveBack(held, from);
    } else {
      held.setRangeText(text, span.start, span.end, "end");
    }
  } else {
    held.setRangeText(text, span.start, span.end, "end");
  }
}

export function rewrite(span: Span, text: string): string | null {
  if (!field) {
    return null;
  }

  isByScript = true;

  try {
    write(field, span, text);
  } finally {
    isByScript = false;
  }

  return field.value;
}

type Line = { copied: string; taken: Span; isCut: boolean };

export function rewriteLine(held: HTMLTextAreaElement, { copied, taken, isCut }: Line): void {
  const { selectionStart: caret } = held;

  const answer = (event: ClipboardEvent): void => {
    event.preventDefault();
    event.stopImmediatePropagation();
    event.clipboardData?.setData("text/plain", copied);
  };

  held.setSelectionRange(taken.start, taken.end);
  document.addEventListener("copy", answer, { capture: true, once: true });
  document.execCommand("copy");
  document.removeEventListener("copy", answer, true);

  if (isCut) {
    command(held, taken, "");
  } else {
    held.setSelectionRange(caret, caret);
  }
}
