import type { FakeRun, Scenario } from "../../script/step";
import { say, use, wait } from "../../script/steps";
import { card, group } from "./workers";

const CHECK = "bun tools/pictures.ts";
const PICTURES = 60;
const NAME = "Check the pictures";

function pictures(id: string): FakeRun {
  return {
    id,
    name: NAME,
    script: `await step("pictures", () => sh("${CHECK}"));`,
    groups: [
      group(
        50,
        { type: "step.start", step: 1, parent: 0, name: "pictures" },
        { type: "command.start", command: 1, parent: 1, text: CHECK },
      ),
      ...[1, 2, 3, 4, 5, 6].map((tenth) =>
        group(
          700,
          { type: "command.line", command: 1, line: `${tenth * 10} pictures compared` },
          { type: "progress", step: 1, done: tenth * 10, total: PICTURES, label: "pictures" },
        ),
      ),
      group(
        200,
        { type: "command.end", command: 1, code: 0, ms: 4_400, characters: 132 },
        { type: "step.end", step: 1, ok: true, ms: 4_402 },
        { type: "end", state: "ok", ms: 4_450, result: `${PICTURES} pictures are the same` },
      ),
    ],
    goesOn: {
      after: 3,
      said:
        `still running after 1.5 s \u00B7 run ${id}\n` +
        "steps: pictures running\n" +
        `at command 1: ${CHECK}\n` +
        "The run goes on by itself. Its report comes to you as a message when it ends, once.",
      report:
        `ok after 4.5 s \u00B7 run ${id} \u00B7 pictures 4.4 s\n` +
        `${PICTURES} pictures are the same`,
    },
  };
}

export const goingOn: Scenario[] = [
  {
    name: "worker-goes-on",
    about: "Runs a worker that goes on after the turn and wakes the agent",
    steps: [
      use(card(pictures("fake-goes-on"), { report: "" })),
      say("The pictures are being checked. I tell you when that is done."),
    ],
  },
  {
    name: "worker-ends-in-turn",
    about: "Runs a worker that goes on and ends while the agent still works",
    steps: [
      use(card(pictures("fake-in-turn"), { report: "" })),
      say("The pictures are being checked. I go on with the list."),
      wait(8000),
      say("The list is written."),
    ],
  },
];
