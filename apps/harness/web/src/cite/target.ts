import { pressedDiff } from "../conversation/select/text";
import { partOf } from "../conversation/select/diffs";
import { entryAround, rangeInside } from "../conversation/select/ends";
import { useSeen } from "../link/store";
import type { Cited } from "../link/types";
import { linesOf } from "./lines";
import { quoteOf } from "./quote";

export type Target = { thread: number; entry: number; what: Cited; range: Range };
type Found = Omit<Target, "thread">;

const REPLY = "[data-reply]";

function replyAround(node: Node): Element | null {
  const element = node instanceof Element ? node : node.parentElement;

  return element?.closest(REPLY) ?? null;
}

function isBlankBetween(from: [Node, number], to: [Node, number]): boolean {
  const range = new Range();

  range.setStart(...from);
  range.setEnd(...to);

  const between = range.cloneContents();

  for (const posted of between.querySelectorAll("time")) {
    posted.remove();
  }

  return between.textContent.trim() === "";
}

function within(reply: Element, range: Range): Range | null {
  const { startContainer, startOffset, endContainer, endOffset } = range;
  const end = reply.childNodes.length;
  const kept = range.cloneRange();

  if (!reply.contains(startContainer)) {
    if (!isBlankBetween([startContainer, startOffset], [reply, 0])) {
      return null;
    }

    kept.setStart(reply, 0);
  }

  if (!reply.contains(endContainer)) {
    if (!isBlankBetween([reply, end], [endContainer, endOffset])) {
      return null;
    }

    kept.setEnd(reply, end);
  }

  return kept;
}

function inReply(): Found | undefined {
  const selection = getSelection();
  const selected = selection?.type === "Range" ? selection.getRangeAt(0) : undefined;

  const reply =
    selected && (replyAround(selected.startContainer) ?? replyAround(selected.endContainer));

  const entry = reply ? entryAround(reply) : undefined;
  const range = reply && selected && within(reply, selected);

  if (!range || entry === undefined) {
    return undefined;
  }

  const text = quoteOf(reply, range);

  return text.trim() === "" ? undefined : { entry, range, what: { kind: "reply", text } };
}

function entryOfDiff(diff: HTMLElement): number | undefined {
  const part = partOf(diff.dataset.diffId ?? "");
  const bodies = [...useSeen.getState().bodies];

  return bodies.find(([, { parts }]) => parts.some((one) => one === part))?.[0];
}

function inDiff(diff: HTMLElement): Found | undefined {
  const range = rangeInside(diff);
  const what = range && linesOf(diff);
  const entry = what && entryOfDiff(diff);

  return entry === undefined || !range || !what ? undefined : { entry, range, what };
}

export function targetNow(): Target | undefined {
  const { scope } = useSeen.getState();

  if (!scope || scope.subAgent !== null) {
    return undefined;
  }

  const diff = pressedDiff();
  const found = (diff && inDiff(diff)) ?? inReply();

  return found && { thread: scope.thread, ...found };
}
