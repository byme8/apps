import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../web/node_modules/@playwright/test";
import { config } from "../cargo-args";
import { type App, say } from "./app";
import { type Case, playAll } from "./support/cases";
import { controlsIn, shownIn } from "./support/words/reading";
import type { Words } from "./support/words/wording";
import { EVERY, LEFT_OUT } from "./words";

const OLD = join(config.root, "..", "harness");
const LONGEST_MS = 12_000;
const LOOK_AGAIN_MS = 250;
const AROUND = 40;
const CONVERSATION = { from: 270, to: 1_000, below: 60 };

function squeezed(words: string): string {
  return words
    .replaceAll("\u2212", "-")
    .replaceAll(/\$(?=\s)/g, "")
    .replaceAll(/\s+/g, "");
}

function difference(what: string, wanted: string, found: string): string[] {
  if (wanted === found) {
    return [];
  }

  let at = 0;

  while (at < wanted.length && wanted[at] === found[at]) {
    at += 1;
  }

  const part = (text: string): string =>
    JSON.stringify(text.slice(Math.max(0, at - 10), at + AROUND));

  return [`${what}: ${part(found)} instead of ${part(wanted)}`];
}

function withoutLeftOut(text: string, folder: string): string {
  const named = text.replaceAll(folder, "{folder}").replaceAll(/\s+/g, " ");

  return LEFT_OUT.reduce((rest, { words }) => (words ? rest.replace(words, "") : rest), named);
}

export async function wordFaults(page: Page, words: Words, folder: string): Promise<string[]> {
  const { rows, below, patches, keys } = await shownIn(page);
  const of = (text: string): string => squeezed(withoutLeftOut(text, folder));
  const missing = (words.patch ?? []).filter((line) => !squeezed(patches).includes(squeezed(line)));

  return [
    ...difference("rows", squeezed(words.rows.join(" ")), of(rows)),
    ...difference("below", squeezed(words.below.join(" ")), of(below)),
    ...difference("keys", (words.keys ?? []).join(" "), keys.join(" ")),
    ...missing.map((line) => `the diff does not show ${JSON.stringify(line)}`),
  ];
}

async function controlFaults(page: Page, { controls }: Words): Promise<string[]> {
  const isLeftOut = (line: string): boolean => {
    return LEFT_OUT.some((part) => part.controls?.test(line) ?? false);
  };

  const found = (await controlsIn(page)).filter((line) => !isLeftOut(line));
  const at = controls.findIndex((line, place) => line !== found[place]);

  if (at < 0 && found.length === controls.length) {
    return [];
  }

  const place = at < 0 ? controls.length : at;

  return [
    `control ${place + 1}: ${found[place] ?? "nothing"} instead of ${controls[place] ?? "nothing"}`,
  ];
}

export async function prepare(page: Page, { message, press = [], hover }: Words): Promise<void> {
  if (message !== "") {
    await say(page, message);
  }

  for (const name of press) {
    await page.locator("[data-entry]").getByRole("button", { name }).first().click();
  }

  if (hover !== undefined) {
    await page.getByRole("button", { name: hover }).first().hover();
  }
}

export async function untilNone(look: () => Promise<string[]>): Promise<string[]> {
  const end = Date.now() + LONGEST_MS;
  let faults = await look();

  while (faults.length > 0 && Date.now() < end) {
    await Bun.sleep(LOOK_AGAIN_MS);
    faults = await look();
  }

  return faults;
}

async function compared(page: Page, words: Words, { room }: App): Promise<string[]> {
  const unprepared = await prepare(page, words).then(
    () => [],
    (error: Error) => [`cannot be played: ${error.message.split("\n", 1)[0]}`],
  );

  const faults = await untilNone(async () => [
    ...(await wordFaults(page, words, room.folder)),
    ...(await controlFaults(page, words)),
  ]);

  return [...unprepared, ...faults];
}

function oldControls(name: string): string[] {
  const file = readFileSync(join(OLD, "snapshots", "macos", `${name}.txt`), "utf8");

  return file.split("\n").flatMap((line) => {
    const [, what = "", title = "", left, top] =
      /^ {2}(.+?) "(.*?)".* (\d+),(\d+) \d+x\d+$/.exec(line) ?? [];

    const { from, to, below } = CONVERSATION;
    const isWanted = Number(left) >= from && Number(left) < to && Number(top) >= below;

    return isWanted && !/select|U\+|Folder:/.test(`${what} ${title}`) ? [title] : [];
  });
}

function tableFaults(): string[] {
  const source = readFileSync(join(OLD, "tools", "snapshots.ts"), "utf8");
  const [, list = ""] = /const EVERY[^=]*= \[([\s\S]*?)\n\];/.exec(source) ?? [];
  const names = [...list.matchAll(/name: "([^"]+)"/g)].map(([, name = ""]) => name);

  return names.flatMap((name) => {
    const left = (EVERY[name]?.controls ?? []).map((line) => {
      return JSON.parse(/"(?:[^"\\]|\\.)*"/.exec(line)?.[0] ?? '""') as string;
    });

    return oldControls(name).flatMap((title) => {
      const at = left.indexOf(title);

      left.splice(at, at < 0 ? 0 : 1);

      return at < 0 ? [`words.ts lacks ${JSON.stringify(title)} of ${name}.txt`] : [];
    });
  });
}

function withoutWorkers(): void {
  window.Worker = class {
    constructor() {
      throw new Error("Workers are refused in this check.");
    }
  } as unknown as typeof Worker;
}

export async function check(browser: Browser): Promise<string[]> {
  const cases: Case[] = Object.entries(EVERY).map(([name, words]) => ({
    name,
    play: (page, app) => compared(page, words, app),
  }));

  const plain = cases.filter(({ name }) => name === "tools-edit" || name === "tools-read");

  const refused = plain.map((one) => ({
    ...one,
    name: `${one.name} without workers`,
    look: { before: withoutWorkers },
  }));

  const old = existsSync(join(OLD, "snapshots")) ? tableFaults() : [];

  return [...old, ...(await playAll(browser, [...cases, ...refused]))];
}
