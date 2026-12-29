import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import type { Page } from "../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../checks/app";
import { MESSAGE_BOX } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = {
  name: string;
  text: string;
  shows?: string;
  message?: string;
  keys?: string[];
  isSmallest?: boolean;
  isDark?: boolean;
};

const SMALLEST = { width: 480, height: 360 };
const FILES = ["notes.txt", "my file.txt", "файл.txt", "src/login.ts", "src/list/rows.ts"];

const SHOWN: Shown[] = [
  { name: "input-commands", text: "/", shows: "/play" },
  { name: "input-commands-dark", text: "/", shows: "/play", isDark: true },
  { name: "input-commands-filtered", text: "/re", shows: "/review" },
  { name: "input-commands-added", message: "commands", text: "/", shows: "/play" },
  { name: "input-command-hint", text: "/pl", shows: "/play", keys: ["Enter"] },
  { name: "input-command-unknown", text: "/nothing" },
  { name: "input-files", text: "Look at @", shows: "notes.txt" },
  { name: "input-files-dark", text: "Look at @", shows: "notes.txt", isDark: true },
  { name: "input-files-second", text: "Look at @", shows: "notes.txt", keys: ["ArrowDown"] },
  { name: "input-files-picked", text: "Look at @my", shows: "my file.txt", keys: ["Enter"] },
  { name: "input-files-no-match", text: "@zzzz", shows: "No files match" },
  { name: "input-files-closed", text: "@no", shows: "notes.txt", keys: ["Escape"] },
  { name: "input-files-smallest", text: "@", shows: "notes.txt", isSmallest: true },
];

function writeFiles(folder: string): void {
  for (const file of FILES) {
    const path = join(folder, file);

    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, "");
  }
}

async function play(page: Page, { text, shows, message, keys = [] }: Shown): Promise<void> {
  if (message !== undefined) {
    await say(page, message);
    await untilIdle(page, "commands");
  }

  await page.getByRole("textbox", { name: "Message", exact: true }).click();
  await page.keyboard.type(text);

  if (shows !== undefined) {
    const row = page.getByRole("option").filter({ hasText: shows });

    await row
      .or(page.getByText(shows, { exact: true }))
      .first()
      .waitFor();
  }

  for (const key of keys) {
    await page.keyboard.press(key);
  }
}

export const scenes: Scene[] = SHOWN.map((shown) => ({
  name: shown.name,
  appearance: shown.isDark ? "dark" : "light",
  subject: [MESSAGE_BOX],
  ...(shown.isSmallest ? { look: SMALLEST } : {}),
  play: async (page, folder) => {
    writeFiles(folder);
    await play(page, shown);
  },
}));
