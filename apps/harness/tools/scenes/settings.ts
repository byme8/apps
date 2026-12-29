import type { Page } from "../../web/node_modules/@playwright/test";
import { choose, selectOf } from "../checks/support/settings/page";
import { type Subject } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = {
  name: string;
  isDark?: boolean;
  isWhole?: boolean;
  env?: Record<string, string>;
  subject?: Subject;
  steps?: (page: Page) => Promise<void>;
};

const SMALLEST = { width: 480, height: 360 };
const WHOLE = { width: 760, height: 1_100 };

async function openModes(page: Page): Promise<void> {
  await selectOf(page).click();
  await page.getByRole("listbox").waitFor();
  await page.mouse.move(0, 0);
}

async function inSmallest(page: Page): Promise<void> {
  await page.setViewportSize(SMALLEST);
}

const MODES: Subject = ['section[aria-label="New threads"]'];

const SHOWN: Shown[] = [
  { name: "settings" },
  { name: "settings-dark", isDark: true },
  { name: "settings-smallest", steps: inSmallest },
  { name: "settings-mode-menu", subject: MODES, steps: openModes },
  { name: "settings-mode-menu-dark", isDark: true, subject: MODES, steps: openModes },
  {
    name: "settings-mode-menu-smallest",
    subject: MODES,
    steps: async (page) => {
      await inSmallest(page);
      await openModes(page);
    },
  },
  {
    name: "settings-mode-bypass",
    subject: MODES,
    steps: (page) => choose(page, "Bypass permissions"),
  },
  {
    name: "settings-mode-bypass-dark",
    isDark: true,
    subject: MODES,
    steps: (page) => choose(page, "Bypass permissions"),
  },
  { name: "settings-mode-auto", subject: MODES, steps: (page) => choose(page, "Auto") },
  { name: "settings-two", isWhole: true, env: { HARNESS_FAKE_SECOND: "ready" } },
  {
    name: "settings-trouble-dark",
    isDark: true,
    isWhole: true,
    env: { HARNESS_FAKE_FIRST: "old", HARNESS_FAKE_SECOND: "missing" },
  },
];

function scene({ name, isDark, isWhole, env, subject = "window", steps }: Shown): Scene {
  return {
    name,
    appearance: isDark ? "dark" : "light",
    subject,
    window: "settings",
    look: { ready: "main" },
    ...(env ? { start: { env } } : {}),
    play: (page) => page.keyboard.press("ControlOrMeta+,"),
    inWindow: async (page) => {
      await page.getByRole("button", { name: "Check again" }).waitFor();
      await (isWhole ? page.setViewportSize(WHOLE) : undefined);
      await steps?.(page);
    },
  };
}

export const scenes: Scene[] = SHOWN.map(scene);
