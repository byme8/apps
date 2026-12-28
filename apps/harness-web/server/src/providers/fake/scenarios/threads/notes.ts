import type { HarnessCall } from "../../../../protocol";
import type { Scenario } from "../../script/step";
import { callHarness } from "../../script/steps";

type Change = Omit<Extract<HarnessCall, { kind: "editGroup" }>, "kind" | "group">;

const GROUP = "Release";
const GOAL = "Goal: no new dependencies\nAsk before a release.";
const LIMIT = 16_000;
const REVISION = /revision (\d+)/i;

function editing(change: Change): HarnessCall {
  return { kind: "editGroup", group: GROUP, ...change };
}

function calling(name: string, about: string, change: Change): Scenario {
  return { name, about, steps: [callHarness(editing(change))] };
}

function writing(name: string, about: string, notes: string): Scenario {
  const read = callHarness(editing({}), ({ text }) => {
    const found = REVISION.exec(text);

    return found ? [callHarness(editing({ notes, revision: Number(found[1]) }))] : [];
  });

  return { name, about, steps: [read] };
}

export const noting: Scenario[] = [
  calling("notes-read", `Reads the notes of the group ${GROUP}`, {}),
  writing("notes-write", "Reads the notes and writes new ones", GOAL),
  writing("notes-empty", "Reads the notes and removes them", ""),
  calling("notes-old", "Writes notes from an old revision, which is refused", {
    notes: GOAL,
    revision: 0,
  }),
  calling("notes-blind", "Writes notes without a revision, which is refused", { notes: GOAL }),
  writing("notes-long", "Writes notes that are too long, which is refused", "n".repeat(LIMIT + 1)),
  writing("notes-limit", "Writes notes of the longest length", "n".repeat(LIMIT)),
];
