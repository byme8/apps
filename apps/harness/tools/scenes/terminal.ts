import { join } from "node:path";

import type { Page } from "../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../checks/app";
import {
  enter,
  openShell,
  PROMPT,
  rowsOf,
  screenOf,
  untilShown,
} from "../checks/support/terminal/shell";
import { until } from "../checks/support/threads";
import { TERMINAL, type Subject } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = {
  name: string;
  look?: Scene["look"];
  subject?: Subject;
  play: (page: Page, folder: string) => Promise<void>;
};

const SMALLEST = { width: 480, height: 360 };
const NARROW = { width: 620, height: 800 };
const REPLY = "Run this to try it";

const COLOURS = String.raw`
for (const i of [0, 1, 2, 3, 4, 5, 6, 7]) {
  const of = (code, words) => "\x1b[" + code + "m" + words + "\x1b[0m";
  console.log(
    of("3" + i, "colour " + i), of("1;3" + i, "bold"), of("9" + i, "bright"), of("4" + i, " back "),
  );
}
console.log("\x1b[2mdim\x1b[0m \x1b[3mitalic\x1b[0m \x1b[4munder\x1b[0m \x1b[7minverse\x1b[0m");
console.log("┌──┐ │日本│ é ✓\n└──┘ │abcd│ e v");
`;

async function showsColours(page: Page, folder: string): Promise<void> {
  await Bun.write(join(folder, "colours.js"), COLOURS);
  await say(page, "reply");
  await untilIdle(page, REPLY);
  await openShell(page);
  await enter(page, "clear; bun colours.js");
  await untilShown(page, "│abcd│");
  await untilShown(page, PROMPT);
}

async function showsVim(page: Page, folder: string): Promise<void> {
  await Bun.write(join(folder, "colours.js"), COLOURS);
  await openShell(page);
  await enter(page, "vim -u NONE -c 'syntax on' -c 'set nu ruler' colours.js");
  await untilShown(page, "colour");
}

async function selects(page: Page, folder: string): Promise<void> {
  await showsColours(page, folder);

  const { x = 0, y = 0 } = (await rowsOf(page).nth(1).boundingBox()) ?? {};

  await page.mouse.move(x + 1, y + 9);
  await page.mouse.down();
  await page.mouse.move(x + 150, y + 45, { steps: 5 });
  await page.mouse.up();
  await page.mouse.move(0, 0);
}

async function fits(page: Page): Promise<void> {
  await openShell(page);
  await enter(page, "clear; echo hello");
  await until(async () => /^hello\n/.test(await screenOf(page)), "the greeting");
}

const SHOWN: Shown[] = [
  { name: "terminal", subject: "window", play: showsColours },
  { name: "terminal-selected", play: selects },
  { name: "terminal-vim", play: showsVim },
  { name: "terminal-narrow", look: NARROW, play: showsColours },
  { name: "terminal-smallest", look: SMALLEST, play: fits },
];

function scene({ name, look, subject = [TERMINAL], play }: Shown, isDark: boolean): Scene {
  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    subject: isDark ? [TERMINAL] : subject,
    ...(look ? { look } : {}),
    play,
  };
}

export const scenes: Scene[] = SHOWN.flatMap((shown) => [scene(shown, false), scene(shown, true)]);
