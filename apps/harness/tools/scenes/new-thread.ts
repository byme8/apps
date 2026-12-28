import type { Page } from "../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../checks/app";
import type { Scene } from "../snapshots";

const SMALLEST = { width: 480, height: 360 };

async function openDraft(page: Page): Promise<void> {
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
  await page.keyboard.press("ControlOrMeta+n");
  await page.getByRole("heading", { name: /What should we build in/ }).waitFor();
}

async function openFolders(page: Page): Promise<void> {
  await openDraft(page);

  await page
    .getByRole("button", { name: /^Folder: / })
    .last()
    .click();

  await page.getByRole("combobox", { name: "Search folders" }).waitFor();
}

export const scenes: Scene[] = [
  { name: "threads-new-draft", appearance: "light", play: openDraft },
  { name: "threads-new-draft-dark", appearance: "dark", play: openDraft },
  { name: "threads-draft-folder", appearance: "light", play: openFolders },
  { name: "threads-draft-smallest", appearance: "light", look: SMALLEST, play: openDraft },
];
