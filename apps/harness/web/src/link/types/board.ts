export type AtBoard = { act: BoardAct };

export type BoardAct =
  | { kind: "switch"; isOn: boolean }
  | { kind: "showBoard" }
  | { kind: "showMain" }
  | { kind: "done"; thread: number };

export type Blocked = "starting" | "noAgent";

export type Apparatus = { isOn: boolean; main: number | null; blocked: Blocked | null };

export type BoardColumn = "waiting" | "working" | "needsYou" | "done";

export type BoardLabel =
  "permission" | "question" | "message" | "result" | "reply" | "stopped" | "failed";

export type BoardCard = {
  thread: number;
  column: BoardColumn;
  label: BoardLabel | null;
  line: string;
  title: string;
  folder: string;
  parent: string | null;
  canSettle: boolean;
  asksToSettle: boolean;
  hasDone: boolean;
  canDrop: boolean;
};
