import type { Update } from "../../../../protocol";
import { OWN_BEGAN, ownEnded } from "../../../own-turn";
import type { Scenario, Step } from "../../script/step";
import { background, say, wait } from "../../script/steps";

function told(update: Update): Step {
  return { do: "behind", change: ({ sink }) => sink(update) };
}

function wakes(steps: Step[], end: Update): Step {
  const own = [background(true), told(OWN_BEGAN), ...steps, told(ownEnded(end)), background(false)];

  return { do: "later", steps: [wait(1_500), ...own] };
}

export const board: Scenario[] = [
  {
    name: "wakes",
    about: "The agent goes on by itself after its turn, and answers",
    steps: [
      say("The build runs. I go on when it is done."),
      wakes([say("The build is done, **without warnings**."), wait(1_500)], {
        event: "turnEnded",
        data: { reason: "endTurn" },
      }),
    ],
  },
  {
    name: "wakes-and-fails",
    about: "The agent goes on by itself after its turn, and that turn fails",
    steps: [
      say("The build runs. I go on when it is done."),
      wakes([wait(1_500)], {
        event: "failed",
        data: {
          kind: "agent",
          message: "The model is overloaded.",
          detail: "",
          sessionEnded: false,
        },
      }),
    ],
  },
];
