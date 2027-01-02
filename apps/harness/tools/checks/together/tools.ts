import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import {
  type Browser,
  type Locator,
  type Page,
  webkit,
} from "../../../web/node_modules/@playwright/test";
import type { Called, HarnessCall } from "../../../server/src/protocol";
import { callTitle, finished } from "../../../server/src/providers/threads";
import { config } from "../../cargo-args";
import { say, untilIdle } from "../app";
import { untilNone } from "../every";
import { played } from "../support/called";
import { type Case, playAll } from "../support/cases";

type Shown = {
  name: string;
  before?: string[];
  scene?: string;
  named?: [from: string, to: string];
  env?: Record<string, string>;
};

const SNAPSHOTS = join(config.root, "..", "harness", "snapshots", "macos");
const FIRST = "Plan the release";
const SECOND = "Fix the login page";
const FOLDER = "/tmp/harness-demo";
const BELOW_SECOND = ["start-under", "start-under"];
const GROUPED = ["start-under", "start-top"];
const RELEASE = ["group-again"];
const IN_TREE = { before: BELOW_SECOND, named: ["Exporter", SECOND] } satisfies Partial<Shown>;
const IN_RELEASE = { before: RELEASE, named: ["“Release”", "“release”"] } satisfies Partial<Shown>;
const STARTED = /^Exporter,.*, Finished/;
const ENDED = /, (done|failed)$|^Used \d+ tools/;
const END_OF_HELP = "answer every request in advance";
const MISSING: Called = { text: "", failed: true };
const OF_TWO = { env: { HARNESS_FAKE_SECOND: "ready" } };

const REPLIED =
  "Needs you, Reply: “I am a fake agent and play scenarios. Send the name of one, for example " +
  "edit, edit slow or questions fast yes. In a mes…”.";

const SHOWN: Shown[] = [
  { name: "start-thread", scene: "together-start" },
  { name: "start-threads" },
  { name: "start-wrong", scene: "together-wrong" },
  { name: "start-other", ...OF_TWO },
  { name: "start-small" },
  { name: "start-stop" },
  { name: "start-wrong-agent" },
  { name: "start-wrong-model", scene: "choose-wrong" },
  { name: "start-wrong-effort" },
  { name: "start-wrong-folder" },
  { name: "write-other" },
  { name: "write-wrong", scene: "messages-wrong" },
  { name: "list-threads", scene: "messages-list", named: ["Needs you, Reply.", REPLIED] },
  { name: "stop-other", scene: "choose-nothing" },
  { name: "stop-write" },
  { name: "stop-wrong" },
  { name: "group-new" },
  { name: "organise", scene: "organise", before: GROUPED },
  { name: "organise-under", before: GROUPED },
  { name: "organise-top", before: GROUPED },
  { name: "organise-circle", scene: "organise-circle", before: GROUPED },
  { name: "organise-wrong", scene: "organise-wrong" },
  { name: "organise-two" },
  { name: "start-in-group", ...IN_RELEASE },
  { name: "group-rename", ...IN_RELEASE },
  { name: "notes-blind", ...IN_RELEASE, scene: "notes-refused" },
  { name: "settle-self" },
  { name: "settle-wrong" },
  { name: "settle-other", ...IN_TREE, scene: "settled-refused" },
  { name: "settle-only", ...IN_TREE },
  { name: "settle-all", ...IN_TREE },
  { name: "settle-write", ...IN_TREE },
];

function titleOf(call: HarnessCall, answer: Called): string {
  return finished(call.kind, answer).title ?? callTitle(call);
}

function sceneFaults(scene: string, titles: string[]): string[] {
  const file = join(SNAPSHOTS, `${scene}.txt`);

  if (!existsSync(file)) {
    return [];
  }

  const old = readFileSync(file, "utf8");

  return titles
    .filter((title) => !old.includes(`pressable "${title}"`))
    .map((title) => `${scene}.txt has no row ${JSON.stringify(title)}`);
}

function squeezed(words: string): string {
  return words.replaceAll(/\s+/g, "");
}

function openOf(page: Page, title: string): Locator {
  return page.getByRole("button", { name: `Actions for “${title}”`, exact: true });
}

async function call(page: Page, message: string, earlier: number): Promise<void> {
  const ended = page.locator("[data-entry]").getByRole("button", { name: ENDED });

  await say(page, message);
  await ended.nth(earlier).waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });
}

async function inThread(page: Page, title: string): Promise<void> {
  await page
    .getByRole("treeitem", { name: `${title}, ` })
    .first()
    .click();

  await openOf(page, title).waitFor();
}

async function prepare(page: Page, before: string[]): Promise<void> {
  await say(page, FIRST);
  await untilIdle(page, END_OF_HELP);
  await page.getByRole("button", { name: "New thread", exact: true }).first().click();
  await page.getByText(END_OF_HELP).waitFor({ state: "hidden" });
  await say(page, SECOND);
  await untilIdle(page, END_OF_HELP);
  await inThread(page, FIRST);

  for (const [at, message] of before.entries()) {
    await call(page, message, at);

    if (message.startsWith("start-")) {
      await page.getByRole("treeitem", { name: STARTED }).nth(at).waitFor();
    }
  }
}

async function opensRun(page: Page): Promise<void> {
  const run = page.locator("[data-entry]").getByRole("button", { name: /^Used \d+ tools/ });

  if ((await run.count()) > 0 && (await run.last().getAttribute("aria-expanded")) === "false") {
    await run.last().click();
  }
}

async function textFaults(row: Locator, text: string): Promise<string[]> {
  await row.click();

  const body = row.locator("xpath=following-sibling::div");

  return untilNone(async () => {
    const found = (await body.textContent()) ?? "";

    if (squeezed(found) !== squeezed(text)) {
      return [`the row says ${JSON.stringify(found)}, not ${text}`];
    }

    return [];
  });
}

async function openingFaults(page: Page, row: Locator, title: string): Promise<string[]> {
  await row.click();
  await openOf(page, title).waitFor();
  await inThread(page, FIRST);

  return [];
}

async function rowFaults(page: Page, title: string, answer: Called): Promise<string[]> {
  const name = `${title}, ${answer.failed ? "failed" : "done"}`;
  const row = page.locator("[data-entry]").getByRole("button", { name, exact: true }).last();

  await opensRun(page);
  await row.waitFor();

  if (answer.about) {
    return openingFaults(page, row, answer.about.title);
  }

  return textFaults(row, answer.text);
}

function inWords<Value>(value: Value, named: [string, string][]): Value {
  const text = named.reduce((rest, [from, to]) => rest.replaceAll(from, to), JSON.stringify(value));

  return JSON.parse(text) as Value;
}

function caseOf({ name, before = [], scene, named, env = {} }: Shown): Case {
  return {
    name,
    start: { env },
    play: async (page, { room }) => {
      const row = played(name);

      if (!row) {
        return ["scenarios.json has no answers of it"];
      }

      await prepare(page, before);
      await call(page, name, before.length);

      const words: [string, string][] = [[FOLDER, room.folder], ...(named ? [named] : [])];
      const answers = inWords(row.answers, words);
      const titles = row.calls.map((call, at) => titleOf(call, answers[at] ?? MISSING));
      const faults = scene ? sceneFaults(scene, titles) : [];

      for (const [at, title] of titles.entries()) {
        faults.push(...(await rowFaults(page, title, answers[at] ?? MISSING)));
      }

      return faults;
    },
  };
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, SHOWN.map(caseOf));
}
