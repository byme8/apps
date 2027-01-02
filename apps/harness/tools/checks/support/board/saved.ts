import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Room } from "../../app";

const SAID: Record<string, string> = {
  tidies: "The tests are sorted by folder. Shall I remove the two that test nothing?",
  ships: "The fix is ready and the tests pass. Shall I push the branch to main?",
  chooses: "The light can be baked for each room or for each floor. Which one do you want?",
  pauses: "I stopped here, as you asked, until the paint flow is repaired.",
  finishes: "All is done: images open large, and they zoom with two fingers.",
};

export function saveScenarios({ root }: Room): void {
  const folder = join(root, "scenarios");

  mkdirSync(folder, { recursive: true });

  for (const [name, text] of Object.entries(SAID)) {
    const acts = [
      { do: "say", text },
      { do: "end", reason: "endTurn" },
    ];

    writeFileSync(join(folder, `${name}.json`), JSON.stringify({ about: name, acts }));
  }
}
