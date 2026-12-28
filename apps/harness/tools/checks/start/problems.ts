import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App, Room } from "../app";
import { type Bare, binOf, copyOf, inBare, putBun, putStub } from "../support/start/bare";
import { messageOf, same } from "../support/threads";
import { pageOf } from "../support/windows";

const AWAY_MS = 700;
const ENOUGH = "1.4.9";
const FURTHER = "in a terminal, then press Retry.";
const NO_GUARD = "The guard that ends every agent when Harness closes did not start";
const NOT_STARTED = "The agent server did not start.";

type Told = { name: string; bare: (room: Room) => Bare; words: string[]; code?: string };

function first(way: string): Told["bare"] {
  return (room) => {
    putBun(room);

    return { env: { HARNESS_FAKE_FIRST: way, HARNESS_FAKE_SECOND: "none" } };
  };
}

function withRuntime(asked: string, started = ""): Told["bare"] {
  return (room) => {
    const script = [
      'import { renameSync, rmSync } from "node:fs";',
      `if (process.argv.at(-1) === "--version") { ${asked} }`,
      `else { ${started} }`,
    ];

    putStub(room, "bun", script.join("\n"));

    return {};
  };
}

const says = (version: string): string => `console.log(${JSON.stringify(version)});`;

function isAway(path: string): string {
  const [at, away] = [path, `${path}.away`].map((one) => JSON.stringify(one));
  const back = `await Bun.sleep(${AWAY_MS}); require("fs").renameSync(${away}, ${at});`;
  const quiet = '{ stdio: ["ignore", "ignore", "ignore"] }';

  return [
    `renameSync(${at}, ${away});`,
    `Bun.spawn([process.execPath, "-e", ${JSON.stringify(back)}], ${quiet}).unref();`,
  ].join(" ");
}

const removes = (path: string): string => `rmSync(${JSON.stringify(path)});`;

const TOLD: Told[] = [
  {
    name: "an agent that is missing",
    bare: first("missing"),
    words: ["Fake agent is not installed.", "It was not found on your PATH.", FURTHER],
    code: "fake-agent install",
  },
  {
    name: "an old agent",
    bare: first("old"),
    words: ["Fake agent is too old.", "Version 0.1.0 is installed, 1.0.0 or newer is needed."],
    code: "fake-agent install",
  },
  {
    name: "an unusable agent",
    bare: first("unusable"),
    words: ["Fake agent did not report its version.", "It did not answer, as it was asked to."],
    code: "fake-agent --version",
  },
  {
    name: "neither Bun nor Node",
    bare: () => ({}),
    words: [
      "Bun or Node is needed.",
      "Neither Bun 1.4 or newer nor Node 26 or newer was found on your PATH.",
      FURTHER,
    ],
    code: "brew install oven-sh/bun/bun",
  },
  {
    name: "an old Bun",
    bare: withRuntime(says("1.0.0")),
    words: ["Bun or Node is needed.", "Bun 1.0.0 is installed, 1.4 or newer is needed."],
    code: "brew install oven-sh/bun/bun",
  },
];

async function untilTold(page: Page, words: string[]): Promise<void> {
  const card = page.locator("main").getByRole("alert");

  for (const said of words) {
    await card.filter({ hasText: said }).waitFor({ timeout: 25_000 });
  }

  await card.getByRole("button", { name: "Retry", exact: true }).waitFor();
}

async function mends(page: Page, room: Room): Promise<void> {
  putBun(room);
  await page.getByRole("button", { name: "Retry", exact: true }).click();
  await page.locator("main").getByRole("alert").waitFor({ state: "detached" });
}

async function offersSettings(page: Page, app: App, browser: Browser): Promise<string[]> {
  await page.getByRole("button", { name: "Open Settings", exact: true }).click();

  const settings = await pageOf(browser, app, "settings");

  await settings.page.getByRole("heading", { name: "Harnesses" }).waitFor();
  await settings.close();

  return settings.faults;
}

function isTold(browser: Browser, { bare, words, code = "" }: Told): Promise<string[]> {
  return inBare(browser, bare, async (page, app) => {
    await messageOf(page).fill("Hello");
    await untilTold(page, words);

    const codes = await page.locator("main").getByRole("alert").locator("code").allInnerTexts();
    const faults = await offersSettings(page, app, browser);
    const isRuntime = words.some((said) => said.startsWith("Bun or Node"));

    if (isRuntime) {
      await mends(page, app.room);
    }

    return [
      ...faults,
      ...same("the command", codes, [code]),
      ...same("the text", await messageOf(page).inputValue(), "Hello"),
    ];
  });
}

const UNSTARTED: Told[] = [
  {
    name: "a server that ends at once",
    bare: withRuntime(says(ENOUGH), 'console.error("no port for you"); process.exit(3);'),
    words: [NOT_STARTED, "no port for you"],
  },
  {
    name: "a server that says nothing",
    bare: withRuntime(says(ENOUGH), "setTimeout(() => undefined, 60_000);"),
    words: [NOT_STARTED],
  },
  {
    name: "a runtime that is gone",
    bare: (room) => withRuntime(`${says(ENOUGH)} ${isAway(join(binOf(room), "bun"))}`)(room),
    words: ["bun could not start the agent server: No such file or directory"],
  },
];

function isUnstarted(browser: Browser, { bare, words }: Told): Promise<string[]> {
  return inBare(browser, bare, async (page, { room }) => {
    await page.waitForTimeout(AWAY_MS * 2);
    await messageOf(page).fill("Hello");
    await untilTold(page, words);

    const settings = await page.getByRole("button", { name: "Open Settings" }).count();

    await mends(page, room);

    return same("the ways to the settings", settings, 0);
  });
}

function guardless(browser: Browser): Promise<string[]> {
  const bare = (room: Room): Bare => {
    return { ...withRuntime(`${says(ENOUGH)} ${removes(copyOf(room))}`)(room), hasOwnCopy: true };
  };

  return inBare(browser, bare, async (page) => {
    await messageOf(page).fill("Hello");

    await untilTold(page, [
      `${NO_GUARD}: No such file or directory`,
      "The agent server was stopped, so nothing was left running. Press Retry to try again.",
    ]);

    return [];
  });
}

export async function check(browser: Browser): Promise<string[]> {
  const plays: [string, () => Promise<string[]>][] = [
    ["a guard that cannot start", () => guardless(browser)],
  ];

  TOLD.forEach((told) => plays.push([told.name, () => isTold(browser, told)]));
  UNSTARTED.forEach((told) => plays.push([told.name, () => isUnstarted(browser, told)]));

  const faults: string[] = [];

  for (const [name, play] of plays) {
    const found = await play().catch((error: Error) => [error.message.split("\n", 3).join(" ")]);

    faults.push(...found.map((fault) => `${name}: ${fault}`));
  }

  return faults;
}
