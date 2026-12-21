import { command, read } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { plan, say, use, wait } from "../../script/steps";
import { LIST, LIST_PATH } from "./files";

const STEPS = [
  "Read how the list keeps its heights",
  "Measure the rows again after a resize",
  "Run the tests of the list",
];

export const planned: Scenario = {
  name: "plan",
  about: "A list of steps that are done one after the other",
  steps: [
    say("This takes three steps."),
    plan(STEPS, 0),
    use(read(LIST_PATH, LIST)),
    plan(STEPS, 1),
    wait(1500),
    plan(STEPS, 2),
    use(command("cargo test -p list", "Run the list's tests", "test result: ok. 60 passed")),
    plan(STEPS, STEPS.length),
    say("All three steps are done."),
  ],
};
