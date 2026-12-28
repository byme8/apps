import type { Scenario } from "../../script/step";
import { forget, say } from "../../script/steps";

export const gone: Scenario = {
  name: "gone",
  about: "Deletes this conversation's file, so that opening it again fails",
  steps: [say("I deleted this conversation. Opening it again will fail."), forget],
};
