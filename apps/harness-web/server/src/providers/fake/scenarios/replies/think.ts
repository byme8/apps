import type { Scenario } from "../../script/step";
import { say, think } from "../../script/steps";

export const thinking: Scenario = {
  name: "think",
  about: "Thoughts before, between and after replies",
  steps: [
    think(`
      The user says that the list jumps. That happens when a row gets a height other than the one
      that was estimated for it.

      There are two places where a height is kept: the list itself and the cache of the rows. If
      only one of them is cleared after a resize, the two disagree and the list jumps by the
      difference.
    `),
    say("The list and the cache of its rows disagree after a resize."),
    think("Clearing both is enough. Measuring every row again would be slow in a long list."),
    say("I clear both in the same place, so that they cannot differ again."),
  ],
};
