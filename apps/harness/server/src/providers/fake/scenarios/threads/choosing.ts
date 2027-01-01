import type { HarnessCall } from "../../../../protocol";
import type { Scenario } from "../../script/step";
import { callHarness, say, wait } from "../../script/steps";

type Wished = Omit<Extract<HarnessCall, { kind: "createThread" }>, "kind" | "title">;

const OTHER = 2;
const UNKNOWN = 99;
const STOP_AFTER_MS = 4000;
const PROMPT = "Fix the exporter\nreply";

function exporter(wished: Wished): HarnessCall {
  return { kind: "createThread", title: "Exporter", ...wished };
}

function starting(name: string, about: string, wished: Wished): Scenario {
  return { name, about, steps: [callHarness(exporter(wished))] };
}

const listAgents: Scenario = {
  name: "list-agents",
  about: "Lists the agents, their models and the folders",
  steps: [callHarness({ kind: "listAgents" })],
};

const STORY: Wished = { model: "small", prompt: "Write a long story\nsteps real" };

const startStop: Scenario = {
  name: "start-stop",
  about: "Starts a thread with another model and stops it a moment later",
  steps: [
    callHarness(exporter(STORY), (answer) => {
      if (!answer.about) {
        return [];
      }

      return [
        wait(STOP_AFTER_MS),
        callHarness({ kind: "stopThread", thread: answer.about.thread }),
        say("I stopped it."),
      ];
    }),
  ],
};

const stopOther: Scenario = {
  name: "stop-other",
  about: `Stops thread ${OTHER}`,
  steps: [callHarness({ kind: "stopThread", thread: OTHER })],
};

const stopWrite: Scenario = {
  name: "stop-write",
  about: `Stops thread ${OTHER} and writes to it`,
  steps: [
    callHarness({ kind: "stopThread", thread: OTHER }),
    callHarness({ kind: "sendMessage", thread: OTHER, text: "Do this instead\nreply" }),
  ],
};

const stopWrong: Scenario = {
  name: "stop-wrong",
  about: "Stops a thread that does not exist, which is refused",
  steps: [callHarness({ kind: "stopThread", thread: UNKNOWN })],
};

export const choosing: Scenario[] = [
  listAgents,
  starting("start-other", "Starts a thread with the second agent and one of its models", {
    agent: "second-fake",
    model: "Second Small",
    mode: "Ask first",
    prompt: PROMPT,
  }),
  starting("start-other-default", "Starts a thread with the second agent and names no mode", {
    agent: "second-fake",
    prompt: PROMPT,
  }),
  starting("start-small", "Starts a thread with another model", {
    model: "small",
    prompt: PROMPT,
  }),
  starting("start-elsewhere", "Starts a thread in another folder", {
    folder: "/tmp/harness-demo/../harness-demo-other/",
    prompt: PROMPT,
  }),
  startStop,
  stopOther,
  stopWrite,
  starting("start-wrong-agent", "Asks for an unknown agent, which is refused", {
    agent: "nobody",
    prompt: PROMPT,
  }),
  starting("start-wrong-model", "Asks for an unknown model, which is refused", {
    model: "wide",
    prompt: PROMPT,
  }),
  starting("start-wrong-effort", "Asks for an effort the model lacks, which is refused", {
    model: "small",
    effort: "high",
    prompt: PROMPT,
  }),
  starting("start-wrong-folder", "Asks for an unknown folder, which is refused", {
    folder: "/nowhere",
    prompt: PROMPT,
  }),
  stopWrong,
];
