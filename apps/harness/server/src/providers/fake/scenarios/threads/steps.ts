import { command, lasting } from "../../script/cards";
import type { Scenario, Step } from "../../script/step";
import { say, use, wait } from "../../script/steps";

const STEPS = 8;
const PAUSE_MS = 1500;

function stepAt(at: number): Step[] {
  const card = command(`echo step ${at}`, `Print step ${at}`, `step ${at}`);

  return [use(lasting(card, PAUSE_MS)), wait(PAUSE_MS)];
}

export const steps: Scenario = {
  name: "steps",
  about: "Eight commands with a pause after each: send a message while it runs to steer it",
  steps: [
    say("I run eight commands. Send a message now and I read it between two of them."),
    ...Array.from({ length: STEPS }, (_, at) => stepAt(at + 1)).flat(),
    say("That was the last step."),
  ],
};
