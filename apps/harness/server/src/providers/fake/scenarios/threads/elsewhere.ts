import type { Scenario } from "../../script/step";
import { continueElsewhere, say } from "../../script/steps";

export const elsewhere: Scenario = {
  name: "elsewhere",
  about: "Continues this conversation outside Harness, so that opening it again finds it changed",
  steps: [
    say("This conversation now goes on elsewhere. Opening it again will find it changed."),
    continueElsewhere,
  ],
};
