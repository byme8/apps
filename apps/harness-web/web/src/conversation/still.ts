export type Ranked<Row> = { row: Row; rank: number; isStill: boolean };
type Chain<Row> = { end: Ranked<Row>; length: number; before: Chain<Row> | undefined };
type List = HTMLElement & { moveBefore: (row: Node, before: Node | null) => void };

const LAST = Number.MAX_SAFE_INTEGER;
const still = new WeakSet<Element>();

function fits<Row>(rows: Ranked<Row>[], { rank }: Ranked<Row>, at: number): boolean {
  return rows.every((other, place) => {
    const isInOrder = place < at ? other.rank <= rank : other.rank >= rank;

    return !other.isStill || isInOrder;
  });
}

export function withArrived<Row>(rows: Ranked<Row>[], arrived: Row): Ranked<Row>[] {
  return rows.map((one, at) => {
    const mayStay = one.row === arrived && fits(rows, one, at);

    return mayStay ? { ...one, isStill: true } : one;
  });
}

export function stayingOf<Row>(rows: Ranked<Row>[]): Set<Row> {
  const chains: Chain<Row>[] = [];
  let longest: Chain<Row> | undefined;

  for (const end of rows.filter((row, at) => fits(rows, row, at))) {
    let before: Chain<Row> | undefined;

    for (const chain of chains) {
      if (chain.end.rank <= end.rank && chain.length > (before?.length ?? 0)) {
        before = chain;
      }
    }

    const chain = { end, length: (before?.length ?? 0) + 1, before };

    chains.push(chain);
    longest = chain.length > (longest?.length ?? 0) ? chain : longest;
  }

  const staying = new Set<Row>();

  for (let chain = longest; chain; chain = chain.before) {
    staying.add(chain.end.row);
  }

  return staying;
}

function rankOf(row: Element): number {
  const entry = row.querySelector<HTMLElement>("[data-entry]")?.dataset.entry;

  return entry === undefined ? LAST : Number(entry);
}

function sort(list: HTMLElement, arrived?: Element): void {
  const found = [...list.children].map((row) => {
    return { row, rank: rankOf(row), isStill: still.has(row) };
  });

  const rows = arrived ? withArrived<Element>(found, arrived) : found;
  const staying = stayingOf(rows);
  let next: Element | null = null;

  for (const { row } of rows.sort((one, other) => one.rank - other.rank).reverse()) {
    if (!staying.has(row)) {
      list.insertBefore(row, next);
    }

    next = row;
  }
}

export function keepStill(inside: Element): void {
  const row = inside.closest("[data-entry]")?.parentElement;
  const list = row?.parentElement;

  if (row && list) {
    (list as List).moveBefore = () => {
      sort(list);
    };

    sort(list, row);
    still.add(row);
  }
}
