import type { HarnessCall } from "../../../../protocol";
import type { Scenario } from "../../script/step";
import { callHarness, say } from "../../script/steps";

const EXPORTER: HarnessCall = {
  kind: "createThread",
  prompt: "Fix the exporter\nreply",
  title: "Exporter",
};

const PRICES: HarnessCall = { kind: "createThread", prompt: "Check the prices\npermissions" };

const one: Scenario = {
  name: "start-thread",
  about: "Starts a thread of its own for one part of the work",
  steps: [
    say("I start a thread for the exporter."),
    callHarness(EXPORTER),
    say("It works on its own now."),
  ],
};

const several: Scenario = {
  name: "start-threads",
  about: "Starts two threads, one of which asks for permission",
  steps: [callHarness(EXPORTER), callHarness(PRICES)],
};

const signedOut: Scenario = {
  name: "start-signed-out",
  about: "Starts a thread whose agent is signed out",
  steps: [
    callHarness({ kind: "createThread", prompt: "Fix the exporter\nsignin", title: "Exporter" }),
  ],
};

const wrong: Scenario = {
  name: "start-wrong",
  about: "Asks for a thread without a prompt, which is refused",
  steps: [callHarness({ kind: "createThread", prompt: " " })],
};

export const startingThreads: Scenario[] = [one, several, signedOut, wrong];
