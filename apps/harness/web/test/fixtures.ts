import { NO_PARTS } from "../src/link/applyParts";
import type {
  Batch,
  Change,
  Composed,
  Entry,
  ListEntry,
  Mark,
  Placed,
  Standing,
} from "../src/link/types";
import { said, type Scene } from "./scenes";

export * from "./scenes";

const MARKS: Mark[] = ["none", "finished", "working", "held", "failed", "asking", "waiting"];

export const PLACED: Placed = {
  parent: null,
  group: null,
  below: 0,
  isFolded: false,
  canSettle: false,
  asksToSettle: false,
  isSettled: false,
};

export const LIST: ListEntry[] = [
  {
    key: "f:/list",
    item: {
      kind: "section",
      name: "list",
      tooltip: "/list",
      folder: "/list",
      count: MARKS.length,
      isCollapsed: false,
      mark: "waiting",
    },
  },
  ...MARKS.map((mark, at): ListEntry => {
    const names = { title: `Thread ${mark}`, folder: null, agent: "Fake agent", unavailable: null };
    const flags = { isDraft: at === 0, hasSession: at > 0, hasUnsent: false };
    const more = { mark, used: 1_766_800_000_000, asksBeforeRemoval: true, level: 0 };
    const place = { placed: PLACED, groupName: null };

    return {
      key: `t:${String(at + 1)}`,
      item: { kind: "thread", id: at + 1, ...names, ...flags, ...more, ...place },
    };
  }),
];

export function composed(number: number, text: string, ...given: Composed["given"]): Change {
  return { kind: "composed", composed: { number, text, given } };
}

const {
  finding,
  reach,
  large,
  sidePanel,
  sidePanelText,
  sidePanelWidth,
  isDetailsHidden: isHidden,
  details,
  foot,
  citations,
  messageBox,
  options,
  commands,
  foundFiles: found,
  drag,
  terminal: panel,
  terminalHeight: height,
} = NO_PARTS;

const ABOVE: Change[] = [
  { kind: "appearance", appearance: "light" },
  { kind: "sidebar", width: 256 },
  { kind: "folders", folders: [] },
];

const PARTS: Change[] = [
  { kind: "note", note: null },
  { kind: "dialog", dialog: null },
  { kind: "finding", finding },
  { kind: "reach", reach },
  { kind: "large", large },
  { kind: "sidePanel", panel: sidePanel, width: sidePanelWidth },
  { kind: "sidePanelText", text: sidePanelText },
  { kind: "details", isHidden, details },
  { kind: "run", foot },
  { kind: "citations", citations },
  { kind: "messageBox", messageBox },
  { kind: "options", options },
  { kind: "commands", commands },
  { kind: "foundFiles", found },
  { kind: "drag", drag },
  { kind: "terminal", panel, height },
];

export function shown({ rows = [], bodies = {}, ...rest }: Scene): Change[] {
  const { thread = 1, shape = { runs: [], ends: [] } } = rest;

  const quiet = {
    inTurn: false,
    status: null,
    activity: null,
    preparing: null,
    trouble: null,
    requests: [],
  };

  const standing: Standing = { agent: "Fake agent", folder: "/list", phase: "ready", ...quiet };
  const entries = rows.map((row, at): Entry => ({ key: at + 1, row }));

  return [
    { kind: "head", head: null },
    { kind: "standing", standing: { ...standing, ...rest.standing } },
    composed(1, rest.composed ?? ""),
    { kind: "picture", scope: { thread, subAgent: null }, entries },
    { kind: "shape", shape },
    ...Object.entries(bodies).map(([key, one]): Change => ({
      kind: "body",
      key: Number(key),
      body: one,
    })),
  ];
}

export function whole(number: number, scene: Scene, list: ListEntry[] = LIST): Batch {
  const items: Change = { kind: "list", isListed: true, items: list };

  return { number, whole: true, changes: [...ABOVE, items, ...PARTS, ...shown(scene)] };
}

export function next(number: number, ...changes: Change[]): Batch {
  return { number, whole: false, changes };
}

export const SWITCH = next(2, ...shown({ thread: 2, rows: [said("elsewhere")], composed: "kept" }));

export const AFTER_A_DROPPED_ONE = next(3, { kind: "grew", key: 1, text: "!" });
