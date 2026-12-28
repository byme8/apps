import { choice, pickOne, pickSeveral } from "../../script/questions";
import type { Scenario } from "../../script/step";
import { askQuestions, say } from "../../script/steps";
import { dedent } from "../../script/text";

const COLUMNS = dedent(`
  +-----------+----------------------+-----------+
  | threads   | conversation         | details   |
  |           |                      |           |
  +-----------+----------------------+-----------+
`);

const ROWS = dedent(`
  +----------------------------------------------+
  | threads                                      |
  +----------------------------------------------+
  | conversation                                 |
  +----------------------------------------------+
`);

const LAYOUT = pickOne({
  header: "Layout",
  text: "Which layout should the window use?",
  choices: [
    choice("Columns", "Side by side, which needs a wide window.", COLUMNS),
    choice("Rows", "One above the other, which fits a narrow window.", ROWS),
  ],
});

const PARTS = pickSeveral({
  header: "Parts",
  text: "Which parts should it show?",
  choices: [
    choice("Sidebar", "The list of threads."),
    choice("Tabs", "The open threads."),
    choice("Status", "One line at the bottom."),
  ],
});

export const questions: Scenario = {
  name: "questions",
  about: "Two questions at once: one answer with a preview, and several answers",
  steps: [
    askQuestions([LAYOUT, PARTS], {
      answered: ([layout, parts]) => [say(`The layout is **${layout}**, with: ${parts}.`)],
      declined: [say("All right, I take the columns and show every part.")],
    }),
  ],
};
