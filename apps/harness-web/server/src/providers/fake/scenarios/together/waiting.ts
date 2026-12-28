import type { Scenario } from "../../script/step";
import { answerSender, ask, callHarness, say, wait } from "../../script/steps";
import { command } from "../../script/cards";
import { error } from "../failures/error";

const SOON_MS = 1500;
const LATER_MS = 3000;
const STATUS = command("git status --short", "Show what is not committed", " M src/list/view.ts");

function starting(name: string, about: string, played: string): Scenario {
  return {
    name,
    about,
    steps: [
      callHarness({
        kind: "createThread",
        title: "Exporter",
        prompt: `Fix the exporter\n${played}`,
      }),
      say("I go on when it reports back."),
    ],
  };
}

const answerLate: Scenario = {
  name: "answer-late",
  about: "Asks for permission and then reports to the thread that wrote",
  steps: [ask(STATUS), answerSender("Done, 3 files")],
};

const answerFailed: Scenario = {
  name: "answer-failed",
  about: "Fails before it reports to the thread that wrote",
  steps: [wait(SOON_MS), ...error.steps, answerSender("Done, 3 files")],
};

const answerSoon: Scenario = {
  name: "answer-soon",
  about: "Reports to the thread that wrote a moment later",
  steps: [wait(LATER_MS), answerSender("Done, 3 files")],
};

export const waitingForThreads: Scenario[] = [
  answerSoon,
  answerLate,
  answerFailed,
  starting("start-soon", "Starts a thread that reports back a moment later", "answer-soon real"),
  starting("start-late", "Starts a thread that asks before it reports back", "answer-late"),
  starting("start-failing", "Starts a thread that fails before it reports back", "answer-failed"),
  {
    name: "start-later",
    about: "Starts a thread a moment later and settles thread 2 after that",
    steps: [
      wait(LATER_MS),
      callHarness({ kind: "createThread", title: "Newcomer", prompt: "Look around\nunknown" }),
      wait(SOON_MS),
      callHarness({ kind: "settleThread", thread: 2 }),
    ],
  },
];
