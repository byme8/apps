import type { Page } from "../../web/node_modules/@playwright/test";
import { messageOf } from "../checks/support/threads";
import { USAGE } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = {
  name: string;
  words: string;
  limits?: string;
  env?: Record<string, string>;
  steps?: (page: Page) => Promise<void>;
};

const SETTLE_MS = 300;

const LOOKS = {
  "": { appearance: "light", look: {} },
  "-dark": { appearance: "dark", look: {} },
  "-smallest": { appearance: "light", look: { width: 480, height: 360 } },
} as const;

async function failAgain(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Refresh limits" }).click();
  await page.getByText("Could not read limits.").waitFor();
  await page.getByText("Could not read limits.").scrollIntoViewIfNeeded();
}

async function pointAtBar(page: Page): Promise<void> {
  const bar = page.getByRole("img", { name: /^Weekly: / });

  await bar.evaluate((line) => line.scrollIntoView({ block: "center", behavior: "instant" }));
  await page.waitForTimeout(SETTLE_MS);
  await bar.hover();
  await page.getByText("Even pace").waitFor();
}

async function showSpend(page: Page): Promise<void> {
  await page.getByText("55%", { exact: true }).scrollIntoViewIfNeeded();
}

const SHOWN: Shown[] = [
  { name: "usage", limits: "usual", words: "91%" },
  { name: "usage-weekly", limits: "weekly", words: "40%" },
  { name: "usage-low", limits: "low", words: "6%" },
  { name: "usage-spend", limits: "spend", words: "Monthly spend", steps: showSpend },
  { name: "usage-empty", limits: "empty", words: "No limits reported." },
  { name: "usage-failed", limits: "usual,fail", words: "91%", steps: failAgain },
  { name: "usage-sign-in", limits: "signIn", words: "Not signed in." },
  {
    name: "usage-no-agent",
    env: { HARNESS_FAKE_FIRST: "missing" },
    words: "No agent is ready.",
  },
  { name: "usage-popover", limits: "usual", words: "91%", steps: pointAtBar },
];

function scenesOf({ name, words, limits, env, steps }: Shown): Scene[] {
  return Object.entries(LOOKS).map(([end, { appearance, look }]) => ({
    name: `${name}${end}`,
    appearance,
    subject: [USAGE],
    look,
    start: { env: { ...env, ...(limits === undefined ? {} : { HARNESS_FAKE_LIMITS: limits }) } },
    play: async (page) => {
      const view = page.getByRole("dialog", { name: "Usage" });

      await messageOf(page)
        .or(page.getByRole("button", { name: "Usage" }))
        .first()
        .waitFor();

      await page.keyboard.press("ControlOrMeta+u");
      await view.getByText(words, { exact: words.endsWith("%") }).waitFor();

      await steps?.(page);
    },
  }));
}

export const scenes: Scene[] = SHOWN.flatMap(scenesOf);
