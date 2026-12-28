import type { Batch, Change, Dialog, Intent, Place } from "../../../../web/src/link/types";
import { next, said, shown } from "../../../../web/test/fixtures";
import { serveBatch } from "../../stub";
import { pictured } from "../pictured";
import { belowOf, childrenOf, listed, offeredTo, reachOf, type State, type Thread } from "./listed";

type Of<Kind extends Intent["kind"]> = Extract<Intent, { kind: Kind }>;
type Answers = { [Kind in Intent["kind"]]?: (state: State, intent: Of<Kind>) => Change[] };

const NEW_GROUP = "New group";
let asked = 0;

const list = (state: State): Change => ({ kind: "list", isListed: true, items: listed(state) });

const finding = ({ threads, isSettled, search }: State): Change => {
  const settled = threads.filter((one) => one.isSettled).length;

  return { kind: "finding", finding: { settled, isSettled, search } };
};

function threadOf({ threads }: State, id: number): Thread {
  const thread = threads.find((one) => one.id === id);

  if (!thread) {
    throw new Error(`the stub has no thread ${id}`);
  }

  return thread;
}

function put(state: State, id: number, place: Place): void {
  const thread = threadOf(state, id);
  const above = place.kind === "under" ? threadOf(state, place.thread) : null;
  const group = place.kind === "group" ? place.group : (above?.group ?? null);

  thread.parent = above?.id ?? null;

  for (const one of [thread, ...belowOf(state, id)]) {
    one.group = group;
  }

  if (above) {
    above.isFolded = false;
  }

  state.threads = [...state.threads.filter((one) => one !== thread), thread];
}

function step({ groups }: State, { group, step: to }: Of<"moveGroup">): void {
  const from = groups.findIndex(({ id }) => id === group);
  const by = { up: from - 1, down: from + 1 };
  const at = to.kind === "at" ? groups.findIndex(({ id }) => id === to.group) : by[to.kind];

  groups.splice(at, 0, ...groups.splice(from, 1));
}

function ask(state: State, dialog: (number: number) => Dialog): Change[] {
  asked += 1;
  state.dialog = dialog(asked);

  return [{ kind: "dialog", dialog: state.dialog }];
}

function answered(state: State): Change {
  state.dialog = null;

  return { kind: "dialog", dialog: null };
}

function makeGroup(state: State, withThread: number | null): Change[] {
  const id = Math.max(0, ...state.groups.map((one) => one.id)) + 1;

  state.groups.unshift({ id, name: NEW_GROUP, notes: "" });

  if (withThread !== null) {
    put(state, withThread, { kind: "group", group: id });
  }

  return [list(state)];
}

function settle(state: State, id: number): Change[] {
  if (belowOf(state, id).length === 0) {
    threadOf(state, id).isSettled = true;

    return [list(state), finding(state)];
  }

  return ask(state, (number) => ({
    kind: "confirm",
    number,
    title: "Settle this thread?",
    about: String(id),
    sentences: [],
    listed: [],
    confirm: "Settle all",
    onlyThis: "Settle only this one",
    isDestructive: false,
  }));
}

function decide(state: State, { choice }: Of<"decide">): Change[] {
  if (state.dialog?.kind !== "confirm") {
    return [answered(state)];
  }

  const id = Number(state.dialog.about);

  if (choice !== "cancel") {
    const thread = threadOf(state, id);
    const below = choice === "confirm" ? belowOf(state, id) : [];

    if (choice === "onlyThis") {
      childrenOf(state, id).forEach((one) => (one.parent = thread.parent));
    }

    [thread, ...below].forEach((one) => (one.isSettled = true));
  }

  return [answered(state), list(state), finding(state)];
}

const ANSWERS: Answers = {
  foldThread: (state, { thread, isFolded }) => {
    threadOf(state, thread).isFolded = isFolded;

    return [list(state)];
  },
  toggle: (state, { section }) => {
    const others = state.closed.filter((one) => one !== section);

    state.closed = others.length < state.closed.length ? others : [...others, section];

    return [list(state)];
  },
  open: (state, { thread }) => {
    state.open = thread;

    return shown({ thread, rows: [said(`This is ${threadOf(state, thread).title}.`)] });
  },
  weigh: (state, { thread }) => {
    return [{ kind: "reach", reach: thread === null ? null : reachOf(state, thread) }];
  },
  move: (state, { thread, place }) => {
    put(state, thread, place);

    return [list(state)];
  },
  moveGroup: (state, intent) => {
    step(state, intent);

    return [list(state)];
  },
  newGroup: (state, intent) => makeGroup(state, intent.with),
  askParent: (state, { thread }) => {
    return ask(state, (number) => {
      state.open = thread;

      return { kind: "parents", number, offered: offeredTo(state, thread) };
    });
  },
  choose: (state, { parent }) => {
    put(state, state.open, { kind: "under", thread: parent });

    return [answered(state), list(state)];
  },
  search: (state, { text }) => {
    state.search = text;

    return [list(state), finding(state)];
  },
  showSettled: (state, { isShown }) => {
    state.isSettled = isShown;
    state.search = "";

    return [list(state), finding(state)];
  },
  settle: (state, { thread }) => settle(state, thread),
  bringBack: (state, { thread }) => {
    threadOf(state, thread).isSettled = false;

    return [list(state), finding(state)];
  },
  decide,
};

export type Core = Awaited<ReturnType<typeof startCore>>;

export async function startCore(state: State, more: Change[] = [], answers: Answers = {}) {
  const first = pictured(list(state), finding(state), ...more);
  let number = 1;

  const tell = (...changes: Change[]): void => {
    const batch: Batch = next((number += 1), ...changes);

    stub.send(batch);
  };

  const hear = (intent: Intent): void => {
    const own = answers[intent.kind] ?? ANSWERS[intent.kind];

    const changes = (own as ((state: State, intent: Intent) => Change[]) | undefined)?.(
      state,
      intent,
    );

    if (changes) {
      tell(...changes);
    }
  };

  const stub = await serveBatch(first, "", { hear });

  const heard = (kind: Intent["kind"]): Intent[] => {
    return (stub.heard as Intent[]).filter((intent) => intent.kind === kind);
  };

  return { ...stub, heard, state, tell, tellList: () => tell(list(state), finding(state)) };
}
