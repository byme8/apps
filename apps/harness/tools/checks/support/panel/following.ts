import { appendFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";

import type { Page } from "../../../../web/node_modules/@playwright/test";
import type { App } from "../../app";
import { is } from "../around";
import {
  fileOf,
  LINE_300,
  LIST,
  openList,
  readFiles,
  scrolled,
  scrollTo,
  sidePanel,
  text,
} from "../panel";

const WITHIN_MS = 1_000;
const LOG_MS = 3_000;
const BETWEEN_WRITES_MS = 20;
const MB = 1024 * 1024;
const LAST_VERSION = "The file is gone. This is its last version.";

async function within(what: string, look: () => Promise<boolean>): Promise<string[]> {
  const start = Date.now();

  while (!(await look())) {
    if (Date.now() - start > WITHIN_MS) {
      return [`${what} took longer than ${WITHIN_MS} ms`];
    }

    await Bun.sleep(20);
  }

  return [];
}

async function edited(page: Page, file: string): Promise<string[]> {
  await scrollTo(page, LINE_300);
  writeFileSync(file, `// new\n${readFileSync(file, "utf8")}`);

  const isNew = async () => (await text(page)).startsWith("// new");
  const faults = await within("an edit", isNew);

  return [...faults, ...(await is("the place after an edit", () => scrolled(page), LINE_300))];
}

async function logged(page: Page, file: string): Promise<string[]> {
  writeFileSync(file, "start\n");
  await is("short", async () => (await text(page)).startsWith("start"), true);

  const end = Date.now() + LOG_MS;
  const seen: number[] = [];
  let written = 0;

  while (Date.now() < end) {
    written += 1;
    appendFileSync(file, `line ${written}\n`);
    await Bun.sleep(BETWEEN_WRITES_MS);

    if (written % 40 === 0) {
      seen.push(Number(/(\d+)\s*$/.exec(await text(page))?.[1] ?? 0));
    }
  }

  const grows = seen.every((line, at) => at === 0 || line > (seen[at - 1] ?? 0));

  return grows ? [] : [`a log without pause stood still: ${seen.join(", ")}`];
}

async function replaced(page: Page, file: string): Promise<string[]> {
  rmSync(file);

  const says = (words: string) => () => sidePanel(page).getByText(words).count();

  const faults = [
    ...(await is("a file that is gone", says(LAST_VERSION), 1)),
    ...(await is("its last text", async () => (await text(page)).startsWith("start"), true)),
  ];

  mkdirSync(file);
  faults.push(...(await is("a folder", says("list.rs is a folder."), 1)));
  rmSync(file, { recursive: true });
  faults.push(...(await is("nothing there", says("list.rs was not found."), 1)));
  writeFileSync(file, Buffer.from([65, 0, 66]));
  faults.push(...(await is("no text", says("list.rs is not text, so it is not shown."), 1)));
  writeFileSync(file, `${"é".repeat(49)}\n`.repeat((3 * MB) / 99));
  faults.push(...(await is("cut", says("The file is long. Only its first 2 MB are shown."), 1)));

  return faults;
}

export async function followed(page: Page, app: App): Promise<string[]> {
  const file = fileOf(app, LIST);

  await readFiles(page);
  await openList(page);

  return [
    ...(await edited(page, file)),
    ...(await logged(page, file)),
    ...(await replaced(page, file)),
  ];
}
