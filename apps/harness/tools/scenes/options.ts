import type { Page } from "../../web/node_modules/@playwright/test";
import { MESSAGE_BOX } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = {
  name: string;
  play?: (page: Page) => Promise<void>;
  isSmallest?: boolean;
  hasSecond?: boolean;
};

const SMALLEST = { width: 480, height: 360 };

async function open(page: Page): Promise<void> {
  const control = page.getByRole("button", { name: /^Options: / });

  await page.getByRole("textbox", { name: "Message", exact: true }).click();
  await page.keyboard.type("a");
  await page.getByRole("button", { name: /^Options: Fake Large/ }).waitFor();
  await page.keyboard.press("Backspace");
  await control.click();
  await page.getByRole("textbox", { name: "Search models" }).waitFor();
  await page.mouse.move(0, 0);
}

async function pickSmall(page: Page): Promise<void> {
  await page.getByRole("option", { name: /^Fake Small/ }).click();
  await page.getByRole("button", { name: /^Options: Fake Small/, includeHidden: true }).waitFor();
}

async function openModes(page: Page): Promise<void> {
  await page.getByRole("button", { name: /: Manual$/ }).click();
  await page.getByRole("menuitemradio").first().waitFor();
}

const SHOWN: Shown[] = [
  { name: "options" },
  { name: "options-search", play: (page) => page.keyboard.type("sm") },
  { name: "options-no-match", play: (page) => page.keyboard.type("zzz") },
  { name: "options-small", play: pickSmall },
  { name: "options-modes", play: openModes },
  { name: "options-smallest", isSmallest: true },
  { name: "picker-two", hasSecond: true },
];

function scene({ name, play, isSmallest, hasSecond }: Shown, isDark: boolean): Scene {
  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    subject: [MESSAGE_BOX],
    ...(isSmallest ? { look: SMALLEST } : {}),
    ...(hasSecond ? { start: { env: { HARNESS_FAKE_SECOND: "ready" } } } : {}),
    play: async (page) => {
      await open(page);
      await play?.(page);
    },
  };
}

export const scenes: Scene[] = SHOWN.flatMap((shown) => [scene(shown, false), scene(shown, true)]);
