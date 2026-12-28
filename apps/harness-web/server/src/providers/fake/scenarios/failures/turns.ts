import { command, failing } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { endWith, say, use } from "../../script/steps";

export const turns: Scenario = {
  name: "turns",
  about: "The turn ends at the limit of requests to the model",
  steps: [
    say("The test still fails. I run it once more."),
    use(failing(command("cargo test -p list", "Run the list's tests", "test result: FAILED"))),
    endWith("maxTurnRequests"),
  ],
};
