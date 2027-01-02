import type {
  AgentCommand,
  AllLimits,
  Apparatus,
  BoardCard,
  Change,
  Citation,
  Details,
  Drag,
  Finding,
  FoundFiles,
  Large,
  MessageBox,
  Options,
  Reach,
  RunFoot,
  SidePanel,
  TerminalPanel,
} from "./types";

export type Parts = {
  finding: Finding;
  reach: Reach | null;
  apparatus: Apparatus;
  board: BoardCard[];
  large: Large | null;
  limits: AllLimits;
  sidePanel: SidePanel | null;
  sidePanelText: string | null;
  sidePanelWidth: number | null;
  isDetailsHidden: boolean;
  details: Details | null;
  foot: RunFoot | null;
  citations: Citation[];
  messageBox: MessageBox;
  options: Options | null;
  commands: AgentCommand[];
  foundFiles: FoundFiles | null;
  drag: Drag | null;
  terminal: TerminalPanel | null;
  terminalHeight: number | null;
};

type PartKind =
  | "finding"
  | "reach"
  | "apparatus"
  | "board"
  | "large"
  | "limits"
  | "sidePanel"
  | "sidePanelText"
  | "details"
  | "run"
  | "citations"
  | "messageBox"
  | "options"
  | "commands"
  | "foundFiles"
  | "drag"
  | "terminal";

export type PartChange = Extract<Change, { kind: PartKind }>;

export const NO_PARTS: Parts = {
  finding: { settled: 0, isSettled: false, search: "" },
  reach: null,
  apparatus: { isOn: false, main: null, blocked: "starting" },
  board: [],
  large: null,
  limits: { server: "starting", agents: [] },
  sidePanel: null,
  sidePanelText: null,
  sidePanelWidth: null,
  isDetailsHidden: false,
  details: null,
  foot: null,
  citations: [],
  messageBox: {
    images: [],
    isAdding: false,
    settled: 0,
    problem: null,
    refusal: null,
    inserts: [],
    canSend: false,
    isBusy: false,
    goes: "now",
    sendMode: null,
    queue: {
      messages: [],
      isHeld: false,
      why: null,
      refusal: null,
      editing: null,
      hasSteering: false,
      canSteer: false,
      canSendNext: false,
    },
  },
  options: null,
  commands: [],
  foundFiles: null,
  drag: null,
  terminal: null,
  terminalHeight: null,
};

export function partChanged(what: PartChange): Partial<Parts> {
  switch (what.kind) {
    case "finding":
      return { finding: what.finding };
    case "reach":
      return { reach: what.reach };
    case "apparatus":
      return { apparatus: what.apparatus };
    case "board":
      return { board: what.cards };
    case "large":
      return { large: what.large };
    case "limits":
      return { limits: what.limits };
    case "sidePanel":
      return { sidePanel: what.panel, sidePanelWidth: what.width };
    case "sidePanelText":
      return { sidePanelText: what.text };
    case "details":
      return { isDetailsHidden: what.isHidden, details: what.details };
    case "run":
      return { foot: what.foot };
    case "citations":
      return { citations: what.citations };
    case "messageBox":
      return { messageBox: what.messageBox };
    case "options":
      return { options: what.options };
    case "commands":
      return { commands: what.commands };
    case "foundFiles":
      return { foundFiles: what.found };
    case "drag":
      return { drag: what.drag };
    case "terminal":
      return { terminal: what.panel, terminalHeight: what.height };
  }
}
