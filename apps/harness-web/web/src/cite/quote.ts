export type Run = { text: string; isNextCell: boolean; isTaken: boolean };

const CELLS = "td, th";
const LINES = "p, h1, h2, h3, h4, h5, h6";
const HOLDERS = "ul, ol, li, blockquote, table, thead, tbody, tr, div, section";
const LEFT_OUT = "button, input, svg, hr";

type Walk = { range: Range; runs: Run[]; open: Run | null };

export function joined(runs: readonly Run[]): string {
  const first = runs.findIndex((run) => run.isTaken || run.text !== "");
  const last = runs.findLastIndex((run) => run.isTaken || run.text !== "");

  return runs.slice(Math.max(first, 0), last + 1).reduce((quote, { text, isNextCell }, at) => {
    const between = isNextCell ? "\t" : "\n";

    return at === 0 ? text : `${quote}${between}${text}`;
  }, "");
}

function takenOf(node: Text, range: Range): string {
  if (!range.intersectsNode(node)) {
    return "";
  }

  const start = node === range.startContainer ? range.startOffset : 0;
  const end = node === range.endContainer ? range.endOffset : node.length;

  return node.data.slice(start, end);
}

function isBlankAt(node: Text): boolean {
  const { data, previousSibling: before, parentElement: holder } = node;
  const isBetween = data.includes("\n") && holder !== null && holder.matches(HOLDERS);

  return data.trim() === "" && (isBetween || before instanceof HTMLInputElement);
}

function textOf(node: Text, range: Range, isCode: boolean): string {
  if (isCode) {
    return takenOf(node, range);
  }

  const isAfterBreak = node.previousSibling instanceof HTMLBRElement && node.data.startsWith("\n");
  const isWithStart = node !== range.startContainer || range.startOffset === 0;
  const text = takenOf(node, range);

  return (isAfterBreak && isWithStart ? text.slice(1) : text).replaceAll("\n", " ");
}

function inlineOf(node: Node, range: Range, isCode: boolean): string {
  if (node instanceof Text) {
    return isBlankAt(node) ? "" : textOf(node, range, isCode);
  }

  if (!(node instanceof Element) || node.matches(LEFT_OUT) || !range.intersectsNode(node)) {
    return "";
  }

  if (node instanceof HTMLBRElement) {
    return "\n";
  }

  const { alt } = node instanceof HTMLElement ? node.dataset : {};

  return alt ?? [...node.childNodes].map((child) => inlineOf(child, range, isCode)).join("");
}

function begin(walk: Walk, isNextCell = false): Run {
  const run = { text: "", isNextCell, isTaken: false };

  walk.runs.push(run);

  return run;
}

function take(child: Node, walk: Walk): void {
  const block = child instanceof Element ? child : null;

  if (block?.matches(HOLDERS)) {
    walk.open = null;
    takeAll(block, walk);
    walk.open = null;
  } else if (block?.matches(`${CELLS}, ${LINES}, pre`)) {
    const isNextCell = block.matches(CELLS) && block.previousElementSibling !== null;

    walk.open = null;

    const run = begin(walk, isNextCell);

    run.isTaken = block.textContent === "" && walk.range.intersectsNode(block);

    run.text = [...block.childNodes]
      .map((inside) => inlineOf(inside, walk.range, block.matches("pre")))
      .join("");
  } else if (block?.matches(LEFT_OUT)) {
    return;
  } else if (block || (child instanceof Text && !isBlankAt(child))) {
    walk.open ??= begin(walk);
    walk.open.text += inlineOf(child, walk.range, false);
  }
}

function takeAll(holder: Element, walk: Walk): void {
  for (const child of holder.childNodes) {
    take(child, walk);
  }
}

export function quoteOf(root: Element, range: Range): string {
  const walk: Walk = { range, runs: [], open: null };

  takeAll(root, walk);

  return joined(walk.runs);
}
