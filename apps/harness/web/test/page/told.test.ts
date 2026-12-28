import { expect, test } from "vitest";

import TEXTS from "../../../server/src/providers/claude/tools/harness-texts.ts?raw";
import POLICY from "../../../src/pages/policy.rs?raw";
import THEME from "../../src/page/theme.ts?raw";

const [, ABOUT = ""] = TEXTS.split("export const ABOUT_SHOW_PAGE");
const [, HOSTS = ""] = POLICY.split("pub const HOSTS");

test("the agent is told of every host a page may load from, but Google's by their name", () => {
  const hosts = [...(HOSTS.split("];")[0] ?? "").matchAll(/"https:\/\/([^"]+)"/g)];
  const named = hosts.map(([, host = ""]) => (host.startsWith("fonts.") ? "Google Fonts" : host));

  expect(named).toHaveLength(7);

  for (const host of named) {
    expect(ABOUT).toContain(host);
  }
});

test("every variable the agent is told of is given to a page", () => {
  const [told = ""] = ABOUT.split("When light or dark");
  const named = [...told.matchAll(/--[a-z][a-z0-9-]*/g)].map(([name]) => name);

  expect(named.length).toBeGreaterThan(15);

  for (const name of named.filter((one) => !one.startsWith("--chart-"))) {
    expect(THEME).toContain(`"${name}"`);
  }
});

test("the agent is told of the offer", () => {
  expect(ABOUT).toContain("harness.offer(text)");
});
