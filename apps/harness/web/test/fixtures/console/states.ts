import type { ConsoleState, LogEntry, Whys } from "../../../src/link/types";

const OPEN_FIRST = "Open a thread in Harness first";
const CRASHED = "The session has crashed. Press Retry in Harness";
const PLAYING = "A scenario is playing. Press Stop playing first";
const SEND_FIRST = "Send a message in Harness first";
const NOTHING_DONE = "Nothing was done by hand since the last message";
const MESSAGE = "Why does the list jump?";
const AT = new Date(2026, 11, 27, 10, 0, 0).getTime();

const FREE: Whys = { act: null, play: null, end: null, takeBack: null, save: null };

function blocked(why: string): Whys {
  return { act: why, play: why, end: why, takeBack: why, save: NOTHING_DONE };
}

export function entry(line: string, more: Partial<LogEntry> = {}): LogEntry {
  return { number: 0, at: AT, line, citations: [], text: "", images: 0, ...more };
}

export function numbered(entries: LogEntry[], from = 1): LogEntry[] {
  return entries.map((one, at) => ({ ...one, number: from + at }));
}

export const STARTED = entry("A new session of Fake agent has started.");
export const HEARD = entry("Message", { text: MESSAGE });

export const START: ConsoleState = {
  thread: 1,
  threadLine: "Thread: New thread \u00b7 Fake agent",
  line: "Send a message in Harness, or play a scenario.",
  next: "",
  answer: null,
  refused: null,
  hint: "No message is waiting: what you do shows up as background work",
  isPlaying: false,
  isPaused: false,
  why: { ...FREE, end: SEND_FIRST, save: NOTHING_DONE },
  tools: [],
  requests: [],
};

export const NO_THREAD: ConsoleState = {
  ...START,
  thread: null,
  threadLine: null,
  line: "Open a thread to play its agent.",
  hint: `${OPEN_FIRST}.`,
  why: blocked(OPEN_FIRST),
};

export const CLOSED: ConsoleState = {
  ...START,
  thread: 2,
  threadLine:
    "Thread: Measure the rows of the list again when the window becomes narrower \u00b7 Fake agent",
  line: "No session is running.",
  next: "Playing starts one.",
};

export const TURN: ConsoleState = {
  ...START,
  threadLine: `Thread: ${MESSAGE} \u00b7 Fake agent`,
  line: "Your turn: you are the agent.",
  next: "Use the buttons, or reply below. End turn hands over to Harness.",
  hint: "Enter streams the reply, Shift+Enter starts a new line",
  why: { ...FREE, save: NOTHING_DONE },
};

export const ACTED: ConsoleState = { ...TURN, why: FREE };

export const SEARCHING: ConsoleState = {
  ...ACTED,
  tools: [
    {
      id: "t1",
      title: "Search for \u201CmeasureRows\u201D",
      output: "src/list.ts:3\nsrc/measure.ts:1",
    },
  ],
};

export const ASKED: ConsoleState = {
  ...ACTED,
  line: "Harness was asked: Allow this change?",
  next: "Answer in Harness, or press Take back under Running.",
  requests: [{ id: "r1", title: "Edit src/list.ts", asked: "Allow this change?" }],
};

export const ANSWERED: ConsoleState = {
  ...ACTED,
  answer: "Allow this change? Answered \u201CAllow\u201D.",
};

export const ENDED: ConsoleState = {
  ...START,
  threadLine: TURN.threadLine,
  line: "Turn ended.",
  next: START.line,
  why: { ...FREE, end: SEND_FIRST },
};

export const CRASH: ConsoleState = {
  ...ENDED,
  line: `${CRASHED}.`,
  next: "",
  hint: `${CRASHED}.`,
  why: { ...blocked(CRASHED), save: null },
};

export const PAUSED: ConsoleState = {
  ...START,
  threadLine: "Thread: Plan \u00b7 Fake agent",
  line: "Paused in plan.",
  next: "Press Next step, Continue or Take over under Scenarios.",
  hint: `${PLAYING}.`,
  isPlaying: true,
  isPaused: true,
  why: { ...blocked(PLAYING), takeBack: null },
};

export const PLAYS: ConsoleState = {
  ...PAUSED,
  line: "Playing plan\u2026",
  next: "",
  isPaused: false,
};

export const REFUSED: ConsoleState = {
  ...ACTED,
  refused: "The page was not shown: the file is too large.",
};

export const TALKED: LogEntry[] = numbered([
  STARTED,
  entry("Permission mode set to Plan."),
  entry("Message", {
    text: "Is this still true?\nThe list jumps when I make the window narrower.",
    images: 2,
    citations: [
      {
        from: "the reply",
        quote:
          "The heights are measured once.\nWhen the width changes, they are too old.\n" +
          "Each row keeps its height.\nA narrower row needs more lines.\nSo the list jumps.",
        comment: "Which rows?",
      },
    ],
  }),
  entry("Steered: Look at the tests too."),
  entry("Allow this change? Answered \u201CAllow\u201D."),
  entry("Which tests should I write? Answered \u201CUnit tests\u201D, \u201CNone\u201D."),
  entry("Stop was pressed."),
  entry("Turn ended: token limit."),
]);
