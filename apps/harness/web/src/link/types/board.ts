export type AtBoard = { act: BoardAct };

export type BoardPlace = "ready" | "needsYou" | "parked" | "done";

export type BoardStep = { kind: "up" } | { kind: "down" } | { kind: "at"; board: string };

export type BoardBy = "none" | "project" | "group";

export type BoardAct =
  | { kind: "switch"; isOn: boolean }
  | { kind: "showBoard" }
  | { kind: "showMain" }
  | { kind: "move"; thread: number; to: BoardPlace }
  | { kind: "look"; thread: number }
  | { kind: "go"; thread: number; isSure: boolean }
  | { kind: "keepBack" }
  | { kind: "start"; thread: number }
  | { kind: "groupBy"; by: BoardBy }
  | { kind: "fold"; board: string; isFolded: boolean }
  | { kind: "moveBoard"; board: string; step: BoardStep }
  | { kind: "newTask"; isShown: boolean }
  | { kind: "fork"; thread: number };

export type Blocked = "starting" | "noAgent";

export type Apparatus = { isOn: boolean; main: number | null; blocked: Blocked | null };

export type BoardColumn = "ready" | "working" | "needsYou" | "parked" | "done";

export type BoardLabel =
  | "permission"
  | "question"
  | "message"
  | "failed"
  | "decide"
  | "check"
  | "reply"
  | "stopped"
  | "waiting";

export type BoardBelow = {
  thread: number;
  title: string;
  column: BoardColumn;
  label: BoardLabel | null;
};

export type BoardWords = { thread: number; text: string };

export type BoardGoing = { tip: BoardWords | null; ask: BoardWords | null };

export type BoardCard = {
  thread: number;
  column: BoardColumn;
  label: BoardLabel | null;
  line: string;
  progress: string;
  risk: string | null;
  title: string;
  board: string | null;
  folder: string;
  parent: string | null;
  forkedFrom: string | null;
  noFork: string | null;
  used: number;
  below: Array<BoardBelow>;
  canSettle: boolean;
  asksToSettle: boolean;
  canMove: boolean;
  canBeReady: boolean;
  canStart: boolean;
  go: string | null;
};

export type BoardLane = { board: string; name: string; isFolded: boolean };

export type BoardLanes = { by: BoardBy; lanes: Array<BoardLane> };

export type Leading = {
  column: BoardColumn | null;
  label: BoardLabel | null;
  line: string;
  written: string;
  needsUser: boolean;
  isBack: boolean;
  waiting: number;
};
