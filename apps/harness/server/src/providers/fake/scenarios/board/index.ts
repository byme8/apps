import type { Scenario } from "../../script/step";
import { say, wait } from "../../script/steps";
import { wakes } from "./waking";

const SOON_MS = 1_500;

export const board: Scenario[] = [
  {
    name: "wakes",
    about: "The agent goes on by itself after its turn, and answers",
    steps: [
      say("The build runs. I go on when it is done."),
      wakes(SOON_MS, [say("The build is done, **without warnings**."), wait(1_500)], {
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
      wakes(SOON_MS, [wait(1_500)], {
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
