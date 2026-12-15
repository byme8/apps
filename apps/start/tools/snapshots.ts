import type { Scene } from "../../Core/tools/snapshot";

const fixture = (extra: Record<string, string> = {}) => () => ({
  NOBS_FIXTURE: "1",
  NOBS_APPEARANCE: "dark",
  ...extra,
});

export const scenes: Scene[] = [
  { name: "launcher", args: [], env: fixture() },
  { name: "search", args: [], env: fixture({ __START_QUERY: "ma" }) },
  { name: "env", args: [], env: fixture({ __START_DIALOG: "env" }) },
];
