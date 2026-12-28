import type { Scenario } from "../../script/step";
import { endWith, say } from "../../script/steps";

export const limit: Scenario = {
  name: "limit",
  about: "The reply is cut off at the token limit",
  steps: [
    say("Here is the whole history of the file, from its first version on. In the first version"),
    endWith("maxTokens"),
  ],
};
