import { command } from "../../script/cards";
import { choice, pickOne } from "../../script/questions";
import type { Scenario } from "../../script/step";
import { ask, askQuestions, say } from "../../script/steps";

const OPEN_MS = 3000;
const CLEAN = command("cargo clean -p list", "Remove the list's build", "Removed 212 files");

const NAME = pickOne({
  header: "Name",
  text: "What should the new example be called?",
  choices: [choice("list", "Short."), choice("long-list", "Says what it shows.")],
});

export const withdrawn: Scenario = {
  name: "withdrawn",
  about: "A request and a question that the agent takes back after three seconds",
  steps: [
    ask(CLEAN, { no: [say("I no longer need the command.")], withdrawnAfter: OPEN_MS }),
    askQuestions([NAME], {
      answered: ([name]) => [say(`The example is called \`${name}\`.`)],
      declined: [say("I name the example `long-list`.")],
      withdrawnAfter: OPEN_MS,
    }),
  ],
};
