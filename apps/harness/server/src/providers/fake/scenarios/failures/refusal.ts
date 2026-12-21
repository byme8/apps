import type { Scenario } from "../../script/step";
import { endWith, say } from "../../script/steps";

export const refusal: Scenario = {
  name: "refusal",
  about: "The model refuses to go on",
  steps: [say("I cannot help with this."), endWith("refusal")],
};
