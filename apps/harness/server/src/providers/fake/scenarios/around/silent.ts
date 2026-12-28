import type { Scenario } from "../../script/step";
import { say, subAgents } from "../../script/steps";

const ID = "sub-1";
const LASTED_MS = 42_000;

export const silent: Scenario = {
  name: "sub-agents-silent",
  about: "A sub-agent that ends without a word",
  steps: [
    subAgents((list) =>
      list.begun({
        id: ID,
        name: "Look at the columns",
        kind: "general-purpose",
        prompt: "Look at the columns of the table.",
        at: Date.now() - LASTED_MS,
      }),
    ),
    subAgents((list) => list.ended(ID, "done")),
    say("The sub-agent has ended and said nothing."),
  ],
};
