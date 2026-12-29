import { command } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { say, use, useSession, wait } from "../../script/steps";

const TESTS = command("cargo test", "Run the tests of the list", "18 passed");
const BETWEEN_MS = 1_500;

export const limits: Scenario = {
  name: "limits",
  about: "The session goes from 30% left to 8% while the agent works",
  steps: [
    useSession(70),
    say("I use up the session step by step."),
    wait(BETWEEN_MS),
    useSession(79),
    use(TESTS),
    wait(BETWEEN_MS),
    useSession(82),
    say("The tests pass. Less than a fifth of the session is left."),
    wait(BETWEEN_MS),
    useSession(92),
    say("The session is nearly used up."),
  ],
};
