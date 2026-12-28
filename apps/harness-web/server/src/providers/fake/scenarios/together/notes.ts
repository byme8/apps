import type { HarnessCall } from "../../../../protocol";
import type { Scenario } from "../../script/step";
import { callHarness, wait } from "../../script/steps";

const GROUP = "Release";
const LATER_MS = 4000;
const REVISION = /revision (\d+)/i;
const THEIRS = "Goal: **ship on Friday**";

function editing(change: { notes?: string; revision?: number }): HarnessCall {
  return { kind: "editGroup", group: GROUP, ...change };
}

export const notesMeanwhile: Scenario = {
  name: "notes-later",
  about: `Writes the notes of the group ${GROUP} a moment later, while the user may edit them`,
  steps: [
    wait(LATER_MS),
    callHarness(editing({}), ({ text }) => {
      const [, revision] = REVISION.exec(text) ?? [];

      if (revision === undefined) {
        return [];
      }

      return [callHarness(editing({ notes: THEIRS, revision: Number(revision) }))];
    }),
  ],
};
