import type {
  Dialog,
  ListEntry,
  Mark,
  Parent,
  Placed,
  Reach,
} from "../../../../web/src/link/types";
import { folderEntry, groupEntry, threadEntry } from "../../../../web/test/fixtures/together";

export type Thread = {
  id: number;
  title: string;
  parent: number | null;
  group: number | null;
  folder: string;
  mark: Mark;
  isFolded: boolean;
  isSettled: boolean;
};

export type Group = { id: number; name: string; notes: string };

export type State = {
  threads: Thread[];
  groups: Group[];
  folders: string[];
  closed: string[];
  open: number;
  search: string;
  isSettled: boolean;
  dialog: Dialog | null;
};

const ACTIVE: Mark[] = ["working", "asking", "waiting"];

export function childrenOf({ threads }: State, parent: number): Thread[] {
  return threads.filter((one) => one.parent === parent && !one.isSettled);
}

export function belowOf(state: State, id: number): Thread[] {
  return childrenOf(state, id).flatMap((one) => [one, ...belowOf(state, one.id)]);
}

function placedOf(state: State, thread: Thread): Partial<Placed> {
  const below = belowOf(state, thread.id).length;
  const { parent, group, isFolded, isSettled, mark } = thread;
  const canSettle = !isSettled && !ACTIVE.includes(mark);

  return {
    parent,
    group,
    below,
    isFolded: isFolded && below > 0,
    isSettled,
    canSettle,
    asksToSettle: below > 0,
  };
}

function entryOf(state: State, thread: Thread, level: number): ListEntry {
  const { id, title, mark } = thread;

  return threadEntry({ id, title, mark, level, placed: placedOf(state, thread) });
}

function treeOf(state: State, thread: Thread, level: number): ListEntry[] {
  const below = thread.isFolded ? [] : childrenOf(state, thread.id);

  return [entryOf(state, thread, level), ...below.flatMap((one) => treeOf(state, one, level + 1))];
}

function hasFound({ search }: State, { title }: Thread): boolean {
  return title.toLowerCase().includes(search.trim().toLowerCase());
}

function sectionOf(state: State, head: ListEntry, own: Thread[]): ListEntry[] {
  const { closed, search } = state;

  if (search.trim() !== "") {
    const found = own.filter((one) => hasFound(state, one));

    return found.length > 0 ? [head, ...found.map((one) => entryOf(state, one, 0))] : [];
  }

  const isCollapsed = closed.includes(head.key);
  const roots = own.filter(({ parent }) => parent === null);
  const rows = isCollapsed ? [] : roots.flatMap((one) => treeOf(state, one, 0));

  return [{ ...head, item: { ...head.item, isCollapsed } as ListEntry["item"] }, ...rows];
}

function settledRows(state: State): ListEntry[] {
  return state.threads
    .filter((one) => one.isSettled && hasFound(state, one))
    .map((one) => {
      const groupName = state.groups.find(({ id }) => id === one.group)?.name ?? null;
      const folder = one.folder.slice(1);
      const { id, title, mark } = one;

      return threadEntry({ id, title, mark, folder, groupName, placed: placedOf(state, one) });
    });
}

export function listed(state: State): ListEntry[] {
  const { groups, folders, isSettled } = state;

  if (isSettled) {
    return settledRows(state);
  }

  const shown = state.threads.filter((one) => !one.isSettled);

  return [
    ...groups.flatMap(({ id, name, notes }, at) => {
      const own = shown.filter(({ group }) => group === id);
      const ends = { isFirst: at === 0, isLast: at === groups.length - 1 };
      const about = { group: id, name, count: own.length, hasNotes: notes !== "", ...ends };

      return sectionOf(state, groupEntry(about), own);
    }),
    ...folders.flatMap((path) => {
      const own = shown.filter(({ group, folder }) => group === null && folder === path);

      return sectionOf(state, folderEntry(path, own.length), own);
    }),
  ];
}

function otherThan(state: State, id: number): Thread[] {
  const own = [id, ...belowOf(state, id).map((one) => one.id)];
  const parent = state.threads.find((one) => one.id === id)?.parent;

  return state.threads.filter((one) => {
    return !one.isSettled && !own.includes(one.id) && one.id !== parent;
  });
}

export function reachOf(state: State, id: number): Reach {
  const thread = state.threads.find((one) => one.id === id);

  return {
    thread: id,
    under: otherThan(state, id).map((one) => one.id),
    groups: state.groups.map(({ id: group, name }) => {
      return { group, name, takes: thread?.group !== group || thread.parent !== null };
    }),
    folder: thread?.group === null && thread.parent === null ? null : (thread?.folder ?? null),
  };
}

export function offeredTo(state: State, id: number): Parent[] {
  return otherThan(state, id).map((one) => {
    const group = state.groups.find((each) => each.id === one.group);

    return { thread: one.id, title: one.title, section: group?.name ?? one.folder.slice(1) };
  });
}
