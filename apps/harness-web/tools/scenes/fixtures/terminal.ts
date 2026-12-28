import { TERMINAL } from "../../../web/test/fixtures/terminal";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

export const scenes: Scene[] = Object.entries(TERMINAL).map(([name, changes]) => ({
  name: `stub-terminal-${name}`,
  appearance: "light",
  batch: pictured(...changes),
}));
