import type { HarnessCall } from "../../../../protocol";
import { command } from "../../script/cards";
import type { Scenario, Step } from "../../script/step";
import { ask, callHarness, say } from "../../script/steps";
import { error } from "../failures/error";

const OTHER = 2;
const UNKNOWN = 99;

const STATUS = command("git status --short", "Show what is not committed", " M src/list/view.ts");

type Settled = Omit<Extract<HarnessCall, { kind: "settleThread" }>, "kind">;

function settling(what: Settled): Step {
  return callHarness({ kind: "settleThread", ...what });
}

function calling(name: string, about: string, what: Settled): Scenario {
  return { name, about, steps: [settling(what)] };
}

export const settlingThreads: Scenario[] = [
  {
    name: "settle-self",
    about: "Settles its own thread",
    steps: [settling({}), say("Done.")],
  },
  calling("settle-other", `Settles thread ${OTHER}`, { thread: OTHER }),
  calling("settle-wrong", "Settles a thread that does not exist, which is refused", {
    thread: UNKNOWN,
  }),
  calling(
    "settle-blind",
    `Settles thread ${OTHER} without saying what of those below, which is refused if there are any`,
    { thread: OTHER },
  ),
  calling("settle-only", `Settles thread ${OTHER} and leaves those below`, {
    thread: OTHER,
    below: false,
  }),
  calling("settle-all", `Settles thread ${OTHER} and all below it`, {
    thread: OTHER,
    below: true,
  }),
  {
    name: "settle-write",
    about: `Settles thread ${OTHER} and writes to it, which brings it back`,
    steps: [
      settling({ thread: OTHER }),
      callHarness({ kind: "sendMessage", thread: OTHER, text: "reply" }),
    ],
  },
  {
    name: "settle-ask",
    about: "Settles its own thread and then asks for permission, which brings it back",
    steps: [settling({}), ask(STATUS)],
  },
  {
    name: "settle-fail",
    about: "Settles its own thread and then fails, which brings it back",
    steps: [settling({}), ...error.steps],
  },
];
