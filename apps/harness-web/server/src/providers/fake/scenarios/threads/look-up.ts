import type { Scenario, Step } from "../../script/step";
import { lookUp, say } from "../../script/steps";

const WORDS = "the";
const FIRST_MATCH = /^\[(\d+)\]/m;

function readFirst(answer: string): Step[] {
  const position = FIRST_MATCH.exec(answer)?.[1];

  if (position === undefined) {
    return [say("I found nothing to read.")];
  }

  return [lookUp({ kind: "read", position: Number(position), count: 1 })];
}

export const lookingUp: Scenario = {
  name: "look-up",
  about: `Searches this conversation for \u201C${WORDS}\u201D and reads the first match`,
  steps: [lookUp({ kind: "search", words: WORDS }, readFirst)],
};
