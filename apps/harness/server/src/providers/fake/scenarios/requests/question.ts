import { choice, pickOne } from "../../script/questions";
import type { Scenario } from "../../script/step";
import { askQuestions, say } from "../../script/steps";

const WIDTH = pickOne({
  header: "Width",
  text: "What should happen to the heights when the window becomes narrower?",
  choices: [
    choice("Measure again", "Exact at once, and slower in a long list."),
    choice("Estimate", "Fast, and the scroll bar moves a little while you scroll."),
  ],
});

export const question: Scenario = {
  name: "question",
  about: "One question with one answer",
  steps: [
    askQuestions([WIDTH], {
      answered: ([answer]) => [say(`You chose: **${answer}**. I do it that way.`)],
      declined: [say("All right, I measure again, as that is always exact.")],
    }),
  ],
};
