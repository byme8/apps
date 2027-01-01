import { NO_PARTS } from "../../src/link/applyParts";
import type {
  AgentLook,
  AgentOption,
  Change,
  KeptImage,
  LevelGroup,
  MessageBox,
  Options,
  WaitingMessage,
} from "../../src/link/types";

const DOT = [
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='160' height='120'%3E",
  "%3Crect width='160' height='120' fill='%23888'/%3E%3C/svg%3E#",
].join("");

export const IMAGES: KeptImage[] = [1, 2].map((at) => ({
  name: `${String(at)}.png`,
  address: DOT,
}));

const MESSAGES: WaitingMessage[] = [
  { key: 1, text: "Then run the tests", about: null, canEdit: true },
  { key: 2, text: "And look at these", about: "1 citation, 2 images", canEdit: true },
  { key: 3, text: "The parser is done.", about: "From \u201cParser\u201d", canEdit: false },
];

export const QUEUE = { ...NO_PARTS.messageBox.queue, messages: MESSAGES };

export function box(more: Partial<MessageBox>): Change {
  return { kind: "messageBox", messageBox: { ...NO_PARTS.messageBox, ...more } };
}

function levels(...names: string[]): LevelGroup[] {
  const all = names.map((name) => ({ value: name.toLowerCase(), name, description: null }));

  return [{ name: null, levels: all }];
}

const MODES: LevelGroup[] = [
  {
    name: null,
    levels: [
      { value: "ask", name: "Ask", description: "Asks before every change." },
      { value: "edits", name: "Accept edits", description: "Asks before commands only." },
    ],
  },
  { name: "Without asking", levels: [{ value: "all", name: "Allow all", description: null }] },
];

const MODELS: LevelGroup[] = [
  ...levels("Large", "Small"),
  { name: "Older", levels: levels("Tiny").flatMap((group) => group.levels) },
];

export const OWN: AgentOption[] = [
  {
    id: "model",
    name: "Model",
    description: null,
    role: "model",
    worth: { kind: "choice", value: "large" },
    isDue: false,
    running: null,
    groups: MODELS,
  },
  {
    id: "effort",
    name: "Effort",
    description: null,
    role: "effort",
    worth: { kind: "choice", value: "medium" },
    isDue: false,
    running: null,
    groups: levels("Low", "Medium", "High"),
  },
  {
    id: "fast",
    name: "Fast",
    description: "Answers sooner.",
    role: "fast",
    worth: { kind: "switch", isOn: false },
    isDue: false,
    running: null,
    groups: [],
  },
  {
    id: "mode",
    name: "Permission mode",
    description: "What the agent may do by itself.",
    role: "mode",
    worth: { kind: "choice", value: "ask" },
    isDue: false,
    running: null,
    groups: MODES,
  },
];

export function look(name: string): AgentLook {
  return { name, colour: "#6b7280", icon: null };
}

export const ONE: Options = {
  model: "Large",
  effort: "Medium",
  about: ["Model: Large", "Effort: Medium", "Fast: Off", "Permission mode: Ask"],
  blocked: null,
  agent: "fake",
  look: look("Fake agent"),
  showsOwn: true,
  own: OWN,
  others: [],
};

export const OTHERS = [
  { id: "other", look: look("Other agent"), models: levels("Second", "Third") },
];

export const MESSAGE_BOX: Record<string, Change[]> = {
  empty: [box({})],
  busy: [box({ canSend: true, isBusy: true, goes: "queue", sendMode: "queue" })],
  waiting: [
    box({
      canSend: true,
      isBusy: true,
      goes: "queue",
      sendMode: "queue",
      queue: { ...QUEUE, hasSteering: true, canSteer: true },
    }),
  ],
  held: [
    box({
      canSend: true,
      queue: {
        ...QUEUE,
        isHeld: true,
        why: "Nothing is sent until you press Send next.",
        canSendNext: true,
      },
    }),
  ],
  edited: [box({ queue: { ...QUEUE, editing: { key: 1, text: "Then run all tests" } } })],
  pictures: [box({ canSend: true, images: IMAGES })],
  adding: [box({ images: IMAGES, isAdding: true, settled: 2 })],
  options: [{ kind: "options", options: ONE }],
  agents: [{ kind: "options", options: { ...ONE, others: OTHERS } }],
  commands: [
    {
      kind: "commands",
      commands: [
        { name: "compact", description: "Make the context smaller", hint: null },
        { name: "review", description: "Review a change", hint: "[branch]" },
      ],
    },
  ],
  files: [
    {
      kind: "foundFiles",
      found: { number: 1, state: "ready", paths: ["src/list/scroll.rs"], isCapped: false },
    },
  ],
  drag: [{ kind: "drag", drag: { number: 1, x: 400, y: 600, isDropped: false } }],
};
