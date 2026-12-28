import { edit, proposedPlan } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { ask, leavePlanMode, say } from "../../script/steps";
import { FIXED_LIST, LIST, LIST_PATH } from "../tools/files";

const PLAN = `
  ## Stop the list from jumping

  1. Return early from \`resize\` when the width is the same.
  2. Otherwise measure every row again.
  3. Run the tests of the list.
`;

export const planMode: Scenario = {
  name: "planmode",
  about: "Asks to carry out a plan, which also leaves the mode Plan",
  steps: [
    ask(proposedPlan(PLAN), {
      yes: [
        leavePlanMode,
        say("I carry out the plan now."),
        ask(edit(LIST_PATH, LIST, FIXED_LIST), { yes: [say("The plan is carried out.")] }),
      ],
      no: [say("All right. What should be different in the plan?")],
    }),
  ],
};
