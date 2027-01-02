import type { Update } from "../../../../protocol";
import { OWN_BEGAN, ownEnded } from "../../../own-turn";
import type { Step } from "../../script/step";
import { background, wait } from "../../script/steps";

function told(update: Update): Step {
  return { do: "behind", change: ({ sink }) => sink(update) };
}

export function wakes(after: number, steps: Step[], end: Update): Step {
  const own = [background(true), told(OWN_BEGAN), ...steps, told(ownEnded(end)), background(false)];

  return { do: "later", steps: [wait(after), ...own] };
}
