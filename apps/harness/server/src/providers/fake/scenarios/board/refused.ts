import type { Called, HarnessCall } from "../../../../protocol";
import type { Scenario, Step } from "../../script/step";
import { callHarness, say } from "../../script/steps";

type Given = Partial<Omit<Extract<HarnessCall, { kind: "giveTask" }>, "kind">>;

const FOLDER = "harness-demo";
const UNKNOWN = 99;
const PROMPT = "Fix the exporter\nreply";
const LINE = "Large files export";
const MAIN = /^(\d+) .*the main thread of Apparatus/m;
const SLOW_START = /^(\d+) \u201CSlow start/m;
const OTHER = /^(\d+) (?!.*the main thread of Apparatus)/m;

function give(given: Given): HarnessCall {
  return { kind: "giveTask", prompt: PROMPT, how: "do", ...given };
}

function told(what: HarnessCall): Step {
  return callHarness(what, ({ text, failed }) => [say(`${failed ? "Refused" : "Done"}: ${text}`)]);
}

function calling(sought: RegExp, calls: (thread: number) => HarnessCall[]): Step[] {
  const found = ({ text }: Called) => calls(Number(sought.exec(text)?.[1] ?? UNKNOWN)).map(told);

  return [callHarness({ kind: "listThreads" }, found)];
}

export const refusals: Scenario[] = [
  {
    name: "board-refused",
    about: "The main agent gives tasks in every wrong way",
    steps: calling(OTHER, (other) => [
      give({ prompt: " ", folder: FOLDER }),
      give({}),
      give({ folder: "/nowhere" }),
      give({ folder: FOLDER, group: "Nowhere" }),
      give({ folder: FOLDER, agent: "nobody" }),
      give({ folder: FOLDER, model: "nothing" }),
      give({ folder: FOLDER, effort: "endless" }),
      give({ thread: UNKNOWN }),
      give({ thread: other, folder: FOLDER, title: "Exporter" }),
      { kind: "createThread", prompt: PROMPT, folder: FOLDER },
      { kind: "report", label: "check", line: LINE },
    ]),
  },
  {
    name: "board-refused-here",
    about: "A thread that is not the main one does what only that one may",
    steps: calling(MAIN, (main) => [
      give({ folder: FOLDER }),
      { kind: "report", label: "check", line: " \n" },
      { kind: "report", label: "check", line: LINE },
      { kind: "sendMessage", thread: main, text: PROMPT },
      { kind: "stopThread", thread: main },
      { kind: "settleThread", thread: main },
      { kind: "organiseThreads", threads: [main], place: { top: true } },
    ]),
  },
  {
    name: "board-below",
    about: "Starts the thread \u201CSlow start\u201D below this one",
    steps: [callHarness({ kind: "createThread", title: "Slow start", prompt: "Look\nreply" })],
  },
  {
    name: "board-settles",
    about: "Settles this thread with all below it, and then \u201CSlow start\u201D alone",
    steps: calling(SLOW_START, (thread) => [
      { kind: "settleThread", below: true },
      { kind: "settleThread", thread },
    ]),
  },
  {
    name: "board-stops",
    about: "Stops the thread \u201CSlow start\u201D",
    steps: calling(SLOW_START, (thread) => [{ kind: "stopThread", thread }]),
  },
];
