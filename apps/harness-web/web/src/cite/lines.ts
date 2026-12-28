import type { DiffPart } from "../code/files";
import { partOf, type Side, textOfSide } from "../conversation/select/diffs";
import { rangeInside, shadowOf } from "../conversation/select/ends";
import { wholeSide } from "../conversation/select/inDiff";
import type { Cited } from "../link/types";

export type Line = { number: number; isRemoved: boolean; text: string; isAfterGap: boolean };
type Lines = Omit<Extract<Cited, { kind: "lines" }>, "kind" | "path">;

const LINE = "[data-line]";
const HUNK = /^@@ -(\d+)(?:,\d+)? \+(\d+)/m;

export function citedLines(lines: readonly Line[]): Lines | undefined {
  const added = lines.filter(({ isRemoved }) => !isRemoved);
  const of = added.length > 0 ? added : lines;
  const [first] = of;
  const last = of.at(-1);
  const text = lines.map((line) => line.text).join("\n");

  const isTorn = of.some(({ number, isAfterGap }, at) => {
    const before = of[at - 1];

    return before !== undefined && !isAfterGap && number !== before.number + 1;
  });

  if (!first || !last || isTorn || text.trim() === "") {
    return undefined;
  }

  const side = added.length > 0 ? "new" : "old";

  return { side, first: first.number, last: last.number, text };
}

function lineAt(node: Node, offset: number, isEnd: boolean): Element | null {
  const inside = node instanceof Element ? node : node.parentElement;
  const near = node.childNodes[isEnd ? offset - 1 : offset];
  const found = inside?.closest(LINE) ?? (near instanceof Element ? near : null);

  return found?.matches(LINE) ? found : null;
}

function startsAt(range: Range, line: Element): boolean {
  const before = new Range();

  before.setStart(line, 0);
  before.setEnd(range.endContainer, range.endOffset);

  return before.toString() === "";
}

function isAfterGap(line: Element, content: Element[]): boolean {
  const before = content[content.indexOf(line) - 1];

  return before !== undefined && !before.matches(LINE);
}

function readLine(line: Element, content: Element[]): Line {
  const { line: number, lineType } = (line as HTMLElement).dataset;

  return {
    number: Number(number),
    isRemoved: lineType === "change-deletion",
    text: line.textContent.replace(/\n$/, ""),
    isAfterGap: isAfterGap(line, content),
  };
}

function selectedLines(root: ShadowRoot, range: Range): Line[] {
  const { startContainer, startOffset, endContainer, endOffset } = range;
  const first = lineAt(startContainer, startOffset, false);
  const last = lineAt(endContainer, endOffset, true);
  const all = [...root.querySelectorAll(LINE)];
  const from = first ? all.indexOf(first) : -1;
  const to = last ? all.indexOf(last) : -1;

  if (!first || !last || from < 0 || to < from) {
    return [];
  }

  const content = [...(first.parentElement?.children ?? [])];
  const end = to > from && startsAt(range, last) ? to : to + 1;

  return withGaps(all.slice(from, end).map((line) => readLine(line, content)));
}

function withGaps(lines: Line[]): Line[] {
  let isPending = false;

  return lines.map((line) => {
    const isGap = line.isAfterGap || isPending;

    isPending = isGap && line.isRemoved;

    return { ...line, isAfterGap: isGap };
  });
}

export function wholeLines(part: DiffPart, side: Side): Lines {
  const text = textOfSide(part, side).replace(/\n$/, "");
  const [, old = "1", now = "1"] = (part.sides ? null : HUNK.exec(part.patch ?? "")) ?? [];
  const first = Number(side === "old" ? old : now);

  return { side, first, last: first + text.split("\n").length - 1, text };
}

export function linesOf(diff: HTMLElement): Cited | undefined {
  const part = partOf(diff.dataset.diffId ?? "");
  const root = shadowOf(diff);
  const range = rangeInside(diff);

  if (!part || !root) {
    return undefined;
  }

  const whole = wholeSide(diff);
  const selected = range && citedLines(selectedLines(root, range));
  const lines = whole ? wholeLines(part, whole) : selected;

  return lines && { kind: "lines", path: part.path, ...lines };
}
