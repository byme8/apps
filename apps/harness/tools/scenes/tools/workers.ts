import type { Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../../checks/app";
import { allow, panelOf, rowOf } from "../../checks/support/acting";
import { ENTRIES } from "../../pictures/subjects";
import type { Play } from "../../pictures/shown";
import type { Scene } from "../../snapshots";

const TALL = { height: 1200 };
const NARROW = { width: 480, height: 1000 };
const GOOD = "Build the list and run its tests";
const PARALLEL = "Check all three parts at once";

async function coloured(page: Page): Promise<void> {
  await panelOf(page).locator('span[style*="color"]').first().waitFor();
}

async function asks(page: Page): Promise<void> {
  await say(page, "worker");
  await coloured(page);
}

async function asksLong(page: Page): Promise<void> {
  await say(page, "worker-long");
  await coloured(page);
  await page.getByRole("button", { name: "More below" }).waitFor();
}

async function good(page: Page): Promise<void> {
  await asks(page);
  await allow(page);
  await untilIdle(page, "The list builds and its tests pass.");
}

function ended(message: string, reply: string): Play {
  return async (page) => {
    await say(page, message);
    await untilIdle(page, reply);
  };
}

function opened(play: Play, title: string): Play {
  return async (page) => {
    await play(page);
    await rowOf(page, title).click();
    await page.getByText("Report to the agent").waitFor();
    await page.locator('[aria-label="Script"] span[style*="color"]').first().waitFor();
  };
}

const failed = ended("worker-failed", "The import is wrong.");
const parallel = ended("worker-parallel", "All three parts are fine.");
const refused = ended("worker-refused", "I may not push that way.");

const stopped = ended("worker-indexed-refused", "I change it with the symbol tools instead.");
const changed = ended("worker-changed-files", "The source is formatted.");
const FORMATTED = "Format the source and generate the types";

async function diffOpen(page: Page): Promise<void> {
  await opened(changed, FORMATTED)(page);
  await page.getByRole("button", { name: "src/server/link.rs, changed" }).click();
  await page.locator("[data-diff-id]").first().waitFor();
}

type Shown = { subject?: Scene["subject"]; look?: Scene["look"]; play: Play };

const SHOWN: Record<string, Shown> = {
  "worker-asks": { subject: "window", play: asks },
  "worker-long-asks": { subject: "window", play: asksLong },
  "worker-good": { play: good },
  "worker-good-open": { look: TALL, play: opened(good, GOOD) },
  "worker-failed": { play: failed },
  "worker-failed-open": { look: TALL, play: opened(failed, "Build the list") },
  "worker-parallel-open": { look: TALL, play: opened(parallel, PARALLEL) },
  "worker-refused": { play: refused },
  "worker-indexed-refused": { play: stopped },
  "worker-indexed-refused-open": {
    look: TALL,
    play: opened(stopped, "Rename a method of the link"),
  },
  "worker-changed": { play: changed },
  "worker-changed-open": { look: TALL, play: opened(changed, FORMATTED) },
  "worker-changed-diff": { look: TALL, play: diffOpen },
};

const IN_NARROW = [
  "worker-asks",
  "worker-long-asks",
  "worker-failed",
  "worker-good-open",
  "worker-indexed-refused",
  "worker-changed",
  "worker-changed-open",
  "worker-changed-diff",
];

function endingOf(appearance: Scene["appearance"], narrow?: Scene["look"]): string {
  if (narrow) {
    return "-narrow";
  }

  return appearance === "dark" ? "-dark" : "";
}

function scene(name: string, appearance: Scene["appearance"], narrow?: Scene["look"]): Scene {
  const { subject = [ENTRIES], play, look = narrow } = SHOWN[name] as Shown;
  const ending = endingOf(appearance, narrow);

  return {
    name: `${name}${ending}`,
    appearance,
    subject,
    ...(look ? { look: { ...look, ...narrow } } : {}),
    play,
  };
}

export const scenes: Scene[] = [
  ...Object.keys(SHOWN).flatMap((name) => [scene(name, "light"), scene(name, "dark")]),
  ...IN_NARROW.map((name) => scene(name, "light", NARROW)),
];
