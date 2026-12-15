import type { Scene } from "../../../tools/snapshot";

const fixture = (extra: Record<string, string> = {}) => () => ({
  A_FIXTURE: "1",
  A_APPEARANCE: "dark",
  ...extra,
});

export const scenes: Scene[] = [
  { name: "launcher", args: [], env: fixture() },
  { name: "search", args: [], env: fixture({ __START_QUERY: "ma" }) },
  { name: "env", args: [], env: fixture({ __START_DIALOG: "env" }) },
];
