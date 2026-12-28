import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import { shortened } from "../support/cases";
import { inScene } from "../support/console/desk";
import { SMALLEST, textOf } from "../support/console/moves";
import { CONSOLE_SCENES, type ConsoleScene } from "../support/console/scenes";

const OLD = join(config.root, "..", "harness");

type Shown = [name: string, scene: ConsoleScene, size?: string];

const AT_ONCE = 3;
const TITLED = /^ {2}(?:[a-z ]+) "([^"U][^"]*)"/;

function missingScenes(): string[] {
  const file = join(OLD, "tools", "console-scenes.ts");

  if (!existsSync(file)) {
    return [];
  }

  const names = [...readFileSync(file, "utf8").matchAll(/name: "(console-[^"]+)"/g)];
  const lacking = names.filter(([, name = ""]) => !(name in CONSOLE_SCENES));

  const isAsMany = names.length === Object.keys(CONSOLE_SCENES).length;

  return [
    ...(isAsMany ? [] : ["the number of scenes differs"]),
    ...lacking.map(([, name]) => `the table lacks ${name}`),
  ];
}

function oldTitles(name: string): string[] {
  const file = join(OLD, "snapshots", "macos", `${name}.txt`);
  const lines = existsSync(file) ? readFileSync(file, "utf8").split("\n") : [];

  return lines.flatMap((line) => TITLED.exec(line)?.[1] ?? []);
}

function wider(page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const parts = [...document.querySelectorAll("html, main, [data-page]")];

    return parts.some(({ scrollWidth, clientWidth }) => scrollWidth > clientWidth);
  });
}

function lacking(where: string, text: string, words: string[]): string[] {
  return words
    .filter((one) => !text.includes(one))
    .map((one) => `${where} lacks ${JSON.stringify(one)}`);
}

async function shown(browser: Browser, name: string, scene: ConsoleScene): Promise<string[]> {
  const { told, faults } = await inScene({ browser }, scene, async ({ console, main }) => {
    const text = await textOf(console);
    const extra = (scene.lacks ?? []).filter((one) => text.includes(one));

    return [
      ...lacking("the console", text, [...new Set([...scene.says, ...oldTitles(name)])]),
      ...lacking("Harness", await textOf(main), scene.harness ?? []),
      ...extra.map((one) => `the console says ${JSON.stringify(one)}`),
      ...((await wider(console)) ? ["the console scrolls sideways"] : []),
    ];
  });

  return [...told, ...faults];
}

export async function check(browser: Browser): Promise<string[]> {
  const scenes = Object.entries(CONSOLE_SCENES);
  const large = scenes.filter(([, { look }]) => !look);

  const small = large.map(([name, scene]): Shown => {
    return [name, { ...scene, look: SMALLEST }, "small"];
  });

  const left: Shown[] = [...scenes, ...small];
  const faults = missingScenes();

  const work = async (): Promise<void> => {
    for (let next = left.shift(); next; next = left.shift()) {
      const [name, scene, size = "usual"] = next;
      const found = await shown(browser, name, scene).catch((error) => [shortened(error)]);

      faults.push(...found.map((fault) => `${name}, ${size}: ${fault}`));
    }
  };

  await Promise.all(Array.from({ length: AT_ONCE }, work));

  return faults;
}
