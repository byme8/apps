import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../Core/tools/snapshot";

const stateDir = (scratch: string) => join(scratch, "state");

const env = (scratch: string) => ({
  NOBS_FIXTURE: "1",
  TASK_MANAGER_STATE_DIR: stateDir(scratch),
});

const inView = (name: string, view: "processes" | "performance"): Scene => ({
  name,
  args: [],
  env,
  prepare: (scratch) => {
    mkdirSync(stateDir(scratch), { recursive: true });
    writeFileSync(join(stateDir(scratch), "settings.json"), JSON.stringify({ view }));
  },
});

export const scenes: Scene[] = [inView("processes", "processes"), inView("performance", "performance")];
