import type { Large, Details, RunFoot, Citation, SidePanel } from "./around";
import type { TerminalPanel, DeviceQuestion, Settings } from "./beside";
import type { Apparatus, BoardGoing, BoardCard, BoardLanes, Leading } from "./board";
import type { MessageBox, AgentCommand, FoundFiles, Drag, Options, NewTask } from "./compose";
import type { ConsoleChange } from "./console";
import type { Scope } from "./intent";
import type { AllLimits } from "./limits";
import type { Entry, Counts, Shape } from "./row";
import type { Standing, Composed } from "./standing";
import type { ListEntry, Head, Folder, Note, Dialog, ThreadTitle } from "./threads";
import type { Reach, Finding } from "./together";

export type Batch = { number: number; whole: boolean; changes: Array<Change> };

export type Change =
  | { kind: "appearance"; appearance: Appearance }
  | { kind: "sidebar"; width: number }
  | { kind: "folders"; folders: Array<Folder> }
  | { kind: "list"; isListed: boolean; items: Array<ListEntry> }
  | { kind: "listItem"; entry: ListEntry }
  | { kind: "listOrder"; keys: Array<string> }
  | { kind: "titles"; titles: Array<ThreadTitle> }
  | { kind: "note"; note: Note | null }
  | { kind: "dialog"; dialog: Dialog | null }
  | { kind: "device"; question: DeviceQuestion | null }
  | { kind: "finding"; finding: Finding }
  | { kind: "reach"; reach: Reach | null }
  | { kind: "apparatus"; apparatus: Apparatus }
  | { kind: "board"; cards: Array<BoardCard> }
  | { kind: "boardLanes"; lanes: BoardLanes }
  | { kind: "boardHere"; card: BoardCard | null }
  | { kind: "boardGoing"; going: BoardGoing }
  | { kind: "leading"; leading: Leading | null }
  | { kind: "limits"; limits: AllLimits }
  | { kind: "large"; large: Large | null }
  | { kind: "sidePanel"; panel: SidePanel | null; width: number | null }
  | { kind: "sidePanelText"; text: string | null }
  | { kind: "details"; isHidden: boolean; details: Details | null }
  | { kind: "run"; foot: RunFoot | null }
  | { kind: "citations"; citations: Array<Citation> }
  | { kind: "messageBox"; messageBox: MessageBox }
  | { kind: "options"; options: Options | null }
  | { kind: "commands"; commands: Array<AgentCommand> }
  | { kind: "foundFiles"; found: FoundFiles | null }
  | { kind: "drag"; drag: Drag | null }
  | { kind: "newTask"; task: NewTask | null }
  | { kind: "terminal"; panel: TerminalPanel | null; height: number | null }
  | { kind: "head"; head: Head | null }
  | { kind: "standing"; standing: Standing }
  | { kind: "composed"; composed: Composed }
  | { kind: "picture"; scope: Scope | null; entries: Array<Entry> }
  | { kind: "entry"; entry: Entry }
  | { kind: "grew"; key: number; text: string }
  | { kind: "order"; keys: Array<number> }
  | { kind: "shape"; shape: Shape }
  | { kind: "body"; key: number; body: Body }
  | { kind: "flush"; number: number }
  | { kind: "settings"; settings: Settings }
  | { kind: "console"; change: ConsoleChange };

export type Appearance = "system" | "light" | "dark";

export type Body = {
  command: string | null;
  paths: Array<string>;
  fields: string | null;
  script?: string;
  parts: Array<Part>;
};

export type Part =
  | { kind: "text"; text: string; language: string | null; isCut: boolean }
  | {
      kind: "diff";
      path: string;
      counts: Counts | null;
      patch: string | null;
      sides: Sides | null;
      isTooLarge: boolean;
    }
  | { kind: "hidden"; what: string };

export type Sides = { old: string | null; new: string };
