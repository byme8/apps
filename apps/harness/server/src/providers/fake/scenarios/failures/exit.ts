import type { Scenario } from "../../script/step";
import { exitServer, say } from "../../script/steps";

export const exit: Scenario = {
  name: "exit",
  about: "The agent server itself dies, and every session with it",
  steps: [
    say("The server ends after this sentence."),
    exitServer("The fake agent has ended the server, as it was asked to."),
  ],
};
