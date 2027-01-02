import type { Citing, SidePanelAct } from "./around";
import type { TerminalAct, DeviceAnswer, SettingsAct } from "./beside";
import type { AtBoard } from "./board";
import type { BoxAct } from "./compose";
import type { ConsoleAct } from "./console";
import type { Place, GroupStep, NotesStep } from "./together";

export type Intent =
  | ({ kind: "send" } & Typed)
  | ({ kind: "typed" } & Typed)
  | { kind: "flushed"; number: number; typed: Typed | null }
  | { kind: "stop"; thread: number }
  | { kind: "retry"; thread: number }
  | ({ kind: "pageMeasured" } & Measured)
  | { kind: "openLink"; url: string }
  | { kind: "again" }
  | { kind: "unfold"; scope: Scope; entry: number }
  | { kind: "fold"; scope: Scope; entry: number }
  | { kind: "answer"; thread: number; request: number; choice: string }
  | ({ kind: "pick" } & PickedAnswer)
  | ({ kind: "typeOther" } & TypedAnswer)
  | { kind: "reply"; thread: number; request: number }
  | { kind: "decline"; thread: number; request: number }
  | { kind: "new"; folder: string | null }
  | { kind: "addFolder" }
  | ({ kind: "folder" } & AtFolder)
  | { kind: "open"; thread: number }
  | { kind: "walk"; to: Walk }
  | { kind: "toggle"; section: string }
  | { kind: "filter"; folders: Array<string> }
  | { kind: "rename"; thread: number }
  | { kind: "remove"; thread: number }
  | { kind: "copySession"; thread: number }
  | { kind: "name"; dialog: number; text: string }
  | { kind: "decide"; dialog: number; choice: Decision }
  | { kind: "drawn"; dialog: number }
  | { kind: "hideNote" }
  | { kind: "sidebarWidth"; width: number }
  | { kind: "paste" }
  | { kind: "quit" }
  | { kind: "compose"; thread: number; act: BoxAct }
  | { kind: "openPage"; thread: number; entry: number }
  | { kind: "openFile"; thread: number; path: string }
  | { kind: "closeLarge"; number: number }
  | { kind: "reloadLarge"; number: number }
  | { kind: "openSiteOutside"; number: number }
  | { kind: "foldThread"; thread: number; isFolded: boolean }
  | { kind: "move"; thread: number; place: Place }
  | { kind: "askParent"; thread: number }
  | { kind: "choose"; dialog: number; parent: number }
  | { kind: "weigh"; thread: number | null }
  | { kind: "newUnder"; thread: number }
  | { kind: "newIn"; group: number }
  | { kind: "newGroup"; with: number | null }
  | { kind: "renameGroup"; group: number }
  | { kind: "moveGroup"; group: number; step: GroupStep }
  | { kind: "deleteGroup"; group: number }
  | { kind: "settle"; thread: number }
  | { kind: "bringBack"; thread: number }
  | { kind: "showSettled"; isShown: boolean }
  | { kind: "search"; text: string }
  | { kind: "openNotes"; group: number }
  | { kind: "notes"; dialog: number; step: NotesStep }
  | { kind: "show"; scope: Scope }
  | { kind: "sidePanel"; thread: number; act: SidePanelAct }
  | { kind: "sidePanelWidth"; width: number }
  | { kind: "keepDetails"; isShown: boolean }
  | { kind: "watchDetails"; isSeen: boolean }
  | { kind: "openFolder"; thread: number }
  | { kind: "openChanges"; thread: number }
  | { kind: "stopWork"; thread: number; work: string }
  | ({ kind: "board" } & AtBoard)
  | ({ kind: "cite" } & Citing)
  | ({ kind: "fork" } & Citing)
  | { kind: "comment"; thread: number; citation: number; text: string }
  | { kind: "uncite"; thread: number; citation: number }
  | { kind: "terminal"; thread: number; act: TerminalAct }
  | { kind: "terminalHeight"; height: number }
  | { kind: "copyText"; text: string }
  | { kind: "settings"; act: SettingsAct }
  | { kind: "openSettings" }
  | ({ kind: "device" } & DeviceAnswer)
  | { kind: "checkLimits"; isAsked: boolean }
  | { kind: "closeWindow" }
  | { kind: "console"; act: ConsoleAct };

export type Typed = { thread: number; composed: number; text: string };

export type Measured = { thread: number; entry: number; height: number };

export type PickedAnswer = { thread: number; request: number; question: number; choice: Choice };

export type TypedAnswer = { thread: number; request: number; question: number; text: string };

export type Choice = { kind: "offered"; at: number } | { kind: "other" };

export type Walk = "earlier" | "next" | "previous";

export type Decision = "confirm" | "onlyThis" | "cancel";

export type AtFolder = { folder: string; act: FolderAct };

export type FolderAct = { kind: "remove" } | { kind: "symbols"; isOn: boolean };

export type Scope = { thread: number; subAgent: string | null };
