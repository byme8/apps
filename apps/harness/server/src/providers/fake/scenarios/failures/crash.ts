import type { Scenario } from "../../script/step";
import { fail, say } from "../../script/steps";

export const crash: Scenario = {
  name: "crash",
  about: "The agent's process dies, and the session with it",
  steps: [
    say("I start with the largest file. Its first half is"),
    fail({
      kind: "agent",
      message: "The process has ended with the code 134.",
      detail: [
        "fatal: the heap is out of memory",
        "    at read (agent/files.js:118:21)",
        "    at open (agent/files.js:64:9)",
        "    at turn (agent/main.js:402:13)",
      ].join("\n"),
      sessionEnded: true,
    }),
  ],
};
