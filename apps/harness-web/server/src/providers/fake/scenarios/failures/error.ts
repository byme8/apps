import type { Scenario } from "../../script/step";
import { fail, say } from "../../script/steps";

export const error: Scenario = {
  name: "error",
  about: "The model cannot be reached; the session goes on after Retry",
  steps: [
    say("I look for the place where the list is measured."),
    fail({
      kind: "agent",
      message: "API Error: 529 The service is overloaded. Try again in a few minutes.",
      detail: "",
      sessionEnded: false,
    }),
  ],
};
