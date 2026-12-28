import type { Scenario, Step } from "../../script/step";
import { say } from "../../script/steps";

const REPLIES = 200;

const SENTENCES = [
  "The row is measured before it is drawn.",
  "`measure` is called once for each row and keeps its height.",
  "The height changes when the window becomes narrower, so it is **measured again** then.",
  "- Rows above the view keep their height.\n- Rows below it are only estimated.",
];

function numbered(at: number): Step {
  return say(`**Reply ${at + 1}**\n\n${SENTENCES[at % SENTENCES.length]}`);
}

export const long: Scenario = {
  name: "long",
  about: `A conversation of ${REPLIES} replies`,
  steps: Array.from({ length: REPLIES }, (_, at) => numbered(at)),
};
