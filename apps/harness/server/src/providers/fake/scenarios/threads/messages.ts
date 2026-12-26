import type { Scenario } from "../../script/step";
import { answerSender, callHarness, say, wait } from "../../script/steps";

const OTHER = 2;
const UNKNOWN = 99;
const ANSWER_AFTER_MS = 1500;

const answerCreator: Scenario = {
  name: "answer-creator",
  about: "Reports a result to the thread that wrote",
  steps: [say("I counted 3 files."), answerSender("Done, 3 files"), say("I told it.")],
};

const startAnswering: Scenario = {
  name: "start-answering",
  about: "Starts a thread that reports back",
  steps: [
    callHarness({
      kind: "createThread",
      prompt: "Fix the exporter\nanswer-creator",
      title: "Exporter",
    }),
  ],
};

const answerAlways: Scenario = {
  name: "answer-always",
  about: "Answers the thread that wrote and asks it to answer again, without end",
  steps: [wait(ANSWER_AFTER_MS), answerSender("Your turn\nanswer-always real")],
};

const startEndless: Scenario = {
  name: "start-endless",
  about: "Starts a thread, and the two answer each other until Stop",
  steps: [
    callHarness({ kind: "createThread", prompt: "Begin\nanswer-always real", title: "Exporter" }),
  ],
};

const writeOther: Scenario = {
  name: "write-other",
  about: `Writes to thread ${OTHER}`,
  steps: [
    callHarness({
      kind: "sendMessage",
      thread: OTHER,
      text: "Please look at the login page\nreply",
    }),
  ],
};

const readOther: Scenario = {
  name: "read-other",
  about: `Reads thread ${OTHER}`,
  steps: [callHarness({ kind: "readThread", thread: OTHER })],
};

const listThreads: Scenario = {
  name: "list-threads",
  about: "Lists the threads",
  steps: [callHarness({ kind: "listThreads" })],
};

const writeWrong: Scenario = {
  name: "write-wrong",
  about: "Writes to a thread that does not exist, which is refused",
  steps: [callHarness({ kind: "sendMessage", thread: UNKNOWN, text: "Are you there?" })],
};

export const messaging: Scenario[] = [
  answerCreator,
  startAnswering,
  answerAlways,
  startEndless,
  writeOther,
  readOther,
  listThreads,
  writeWrong,
];
