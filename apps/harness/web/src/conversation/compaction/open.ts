import { create } from "zustand";

import { keyOf } from "../../link/scope";
import { useSeen } from "../../link/store";
import type { Row, Scope } from "../../link/types";

export type Compaction = Extract<Row, { kind: "compaction" }>;

type Opened = { key: string; entry: number };

const useOpened = create<{ opened: Opened | null }>()(() => ({ opened: null }));

function isAt(opened: Opened | null, scope: Scope | null): opened is Opened {
  return opened !== null && scope !== null && opened.key === keyOf(scope);
}

export function useIsOpen(entry: number): boolean {
  const opened = useOpened((state) => state.opened);
  const isHere = useSeen(({ scope }) => isAt(opened, scope));

  return isHere && opened?.entry === entry;
}

export function useOpenCompaction(): Compaction | null {
  const opened = useOpened((state) => state.opened);

  const row = useSeen(({ scope, rows, large }) =>
    isAt(opened, scope) && large === null ? rows.get(opened.entry) : undefined,
  );

  return row?.kind === "compaction" && row.summary ? row : null;
}

export function isAnyOpen(): boolean {
  const { opened } = useOpened.getState();
  const { scope, rows, large } = useSeen.getState();

  return isAt(opened, scope) && large === null && rows.has(opened.entry);
}

export function close(): void {
  useOpened.setState({ opened: null });
}

export function toggle(entry: number): void {
  const { scope } = useSeen.getState();
  const { opened } = useOpened.getState();
  const isOpen = isAt(opened, scope) && opened.entry === entry;

  useOpened.setState({ opened: isOpen || !scope ? null : { key: keyOf(scope), entry } });
}
