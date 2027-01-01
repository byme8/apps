import type { Page } from "../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../checks/app";
import { SMALLEST } from "../checks/support/around";
import { paste, picture, png, untilTiles } from "../checks/support/files";
import { messageOf } from "../checks/support/threads";
import { MESSAGE_BOX, type Subject } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Shown = { subject?: Subject; play: (page: Page) => Promise<void> };

const MANY = 20;

async function add(page: Page, count: number): Promise<void> {
  const sizes = Array.from({ length: count }, (_, at) => png(80 + at * 20, 60 + (at % 3) * 40));

  await page.getByPlaceholder("Message Fake agent").waitFor();

  await paste(
    page,
    sizes.map((bytes, at) => picture(`${at}.png`, bytes)),
  );

  await untilTiles(page, count);
}

const many = (page: Page): Promise<void> => add(page, MANY);

const SHOWN: Record<string, Shown> = {
  "input-image": {
    play: async (page) => {
      await add(page, 1);
      await messageOf(page).fill("What is wrong in this picture?");
    },
  },
  "input-images-many": { play: many },
  "input-images-smallest": {
    play: async (page) => {
      await many(page);
      await page.setViewportSize(SMALLEST);
    },
  },
  "input-image-broken": {
    play: async (page) => {
      await page.getByPlaceholder("Message Fake agent").waitFor();
      await paste(page, [picture("broken.png", Buffer.from("no picture"))]);
      await page.getByText("This file is not an image Fake agent takes.").waitFor();
    },
  },
  "input-sent": {
    subject: ['[data-entry] :has(> div > button[aria-label^="Enlarge"]) > *'],
    play: async (page) => {
      await add(page, 2);
      await say(page, "What is wrong in these pictures?\nthink");
      await untilIdle(page, "I clear both in the same place");
    },
  },
  "picture-zoomed": { subject: "window", play: openZoomed },
};

async function openZoomed(page: Page): Promise<void> {
  await add(page, 2);
  await say(page, "What is wrong in these pictures?\nthink");
  await untilIdle(page, "I clear both in the same place");
  await page.getByRole("button", { name: "Enlarge" }).first().click();
  await page.getByRole("button", { name: "Zoom in" }).click({ clickCount: 3 });
  await page.getByText("200%").waitFor();
  await page.mouse.move(0, 0);
}

const IN_DARK = ["input-image", "input-sent", "picture-zoomed"];

function scene(name: string, { subject = [MESSAGE_BOX], play }: Shown, isDark: boolean): Scene {
  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    subject,
    play,
  };
}

export const scenes: Scene[] = Object.entries(SHOWN).flatMap(([name, shown]) => {
  const both = IN_DARK.includes(name) ? [false, true] : [false];

  return both.map((isDark) => scene(name, shown, isDark));
});
