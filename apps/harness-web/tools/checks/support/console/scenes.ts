import type { Page } from "../../../../web/node_modules/@playwright/test";
import type { Look } from "../../app";
import {
  ask,
  button,
  type Desk,
  endAs,
  MESSAGE,
  openForm,
  REPLIED,
  REPLY_FIELD,
  reply,
  SMALLEST,
  YOUR_TURN,
} from "./moves";
import {
  askToEdit,
  endings,
  endReplied,
  goneThread,
  LOGIN,
  playPaused,
  ROWS,
  saveWrongly,
  searching,
  twoQuestions,
  twoThreads,
} from "./steps";

export type ConsoleScene = {
  before?: (main: Page) => Promise<void>;
  hasNoFolder?: boolean;
  look?: Look;
  isDark?: boolean;
  steps?: (desk: Desk) => Promise<void>;
  says: string[];
  harness?: string[];
  lacks?: string[];
};

const START = "Send a message in Harness, or play a scenario.";
const NEW_SESSION = "A new session of Fake agent has started.";
const IN_TURN = "Enter streams the reply, Shift+Enter starts a new line";

const KINDS = [
  "Think",
  "Read",
  "Edit",
  "Create",
  "Command",
  "Search",
  "Fetch",
  "Other tool",
  "Question",
  "Plan",
];

const GROUPS = ["Replies", "Tools", "Requests", "Failures", "Threads", "Saved"];
const ALWAYS = [...KINDS, ...GROUPS, "Agent console", "Speed", "Slow", "Real", "Fast", "Log"];

const TURN: ConsoleScene = {
  steps: searching,
  says: ["Running", "Search for “measureRows”", "Output", "src/list.ts:3", "Failed", "Done"],
  harness: [REPLIED, "Search for “measureRows”"],
};

const ASKED: ConsoleScene = {
  steps: askToEdit,
  says: [
    "Harness was asked: Allow this change?",
    "Answer in Harness, or press Take back under Running.",
    "Running",
    "Edit src/list.ts",
    "Take back",
  ],
  harness: ["Allow this change?", "Edit src/list.ts"],
};

const AT_START: ConsoleScene = {
  says: [
    ...ALWAYS,
    "Thread: New thread · Fake agent",
    "No session is running.",
    "Playing starts one.",
    "Off",
    "steps",
    "Act as the agent",
    "Save as scenario",
    REPLY_FIELD,
    "End turn",
    "No message is waiting: what you do shows up as background work",
  ],
};

export const CONSOLE_SCENES: Record<string, ConsoleScene> = {
  "console-no-thread": {
    hasNoFolder: true,
    says: [...ALWAYS, "Open a thread to play its agent.", "Open a thread in Harness first."],
    lacks: ["Thread: "],
  },
  "console-two-threads": {
    before: twoThreads,
    says: [`Thread: ${ROWS} · Fake agent`, "No session is running.", "Playing starts one."],
    harness: [LOGIN],
  },
  "console-gone": {
    before: goneThread,
    steps: reply,
    says: [`Thread: ${LOGIN} · Fake agent`, NEW_SESSION],
    harness: [REPLIED],
  },
  "console-thread-scenarios": {
    steps: async ({ console }) => {
      await console.getByRole("button", { name: /^Threads, \d+$/ }).click();
      await button(console, "Play steps").waitFor();
    },
    says: [
      "steps",
      "commands",
      "history",
      "gone",
      "Try: steer a message into it.",
      "Try: type / in Harness before and after it.",
      "Try: restart Harness, then open the thread again.",
    ],
  },
  "console-start": AT_START,
  "console-dark": { ...AT_START, isDark: true },
  "console-small": { ...AT_START, look: SMALLEST },
  "console-message": {
    steps: ask,
    says: [`Thread: ${MESSAGE} · Fake agent`, YOUR_TURN, "Message", MESSAGE, IN_TURN],
    harness: [MESSAGE],
  },
  "console-turn": TURN,
  "console-turn-dark": { ...TURN, isDark: true },
  "console-edit": {
    steps: async (desk) => {
      await ask(desk);
      await openForm(desk.console, "Edit");
    },
    says: [
      "File",
      "src/list.ts",
      "Text before",
      "Text after",
      "measureRows();",
      "Ask for permission first",
      "Finish",
      "Later",
      "Close",
      "Ask for permission",
    ],
  },
  "console-question": {
    steps: twoQuestions,
    says: [
      "What should happen to the rows when the window becomes narrower?",
      "Which tests should I write?",
      "Choices, one on each line",
      "Short name",
      "Several may be picked",
      "Remove question",
      "Add a question",
      "Ask questions",
    ],
  },
  "console-plan": {
    steps: async (desk) => {
      await ask(desk);
      await openForm(desk.console, "Plan");
    },
    says: ["Read the list", "Measure the rows again", "To do", "Doing", "Add a step", "Show plan"],
  },
  "console-asked": ASKED,
  "console-asked-small": { ...ASKED, look: SMALLEST },
  "console-endings": {
    steps: endings,
    says: [
      "Token limit",
      "Too many turns",
      "Refusal",
      "Sign-in error",
      "Agent error",
      "Crash",
      "Server exit",
    ],
  },
  "console-ended": { steps: endReplied, says: ["Turn ended.", START], harness: [REPLIED] },
  "console-crashed": {
    steps: async (desk) => {
      await ask(desk);
      await endAs(desk, "Crash");
      await button(desk.main, "Retry").waitFor();
    },
    says: ["The session has crashed. Press Retry in Harness.", "The session has crashed."],
    harness: ["Retry"],
  },
  "console-playing": {
    steps: playPaused,
    says: [
      "Paused in plan.",
      "Press Next step, Continue or Take over under Scenarios.",
      "Stop playing",
      "Next step",
      "Continue",
      "Take over",
      "You played plan.",
      "A scenario is playing. Press Stop playing first.",
    ],
    harness: ["This takes three steps."],
  },
  "console-save": {
    steps: saveWrongly,
    says: [
      "Name",
      "my turn",
      "Use letters, digits and dashes only.",
      "Description",
      "Cancel",
      "Save scenario",
    ],
  },
};
