import { rmSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { inApp, makeRoom, openPage, removeRoom, type Room, say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import {
  fieldOf,
  holdFiles,
  notDrawn,
  paste,
  pasteHeld,
  picture,
  png,
  tilesOf,
  untilTiles,
} from "../support/files";

type Timed = Window & { late: number[] };
type Late = { without: number; during: number };

const MANY = 20;
const ROWS_SHOWN = 208;
const BROKEN = "This file is not an image Fake agent takes.";
const KEYS = 60;
const BETWEEN_KEYS_MS = 30;
const LONGEST_KEY_MS = 50;
const LONGEST_KEEP_MS = 60_000;
const FRAME_MS = 17;
const TIMES = 3;
const NOISE = { width: 2700, height: 2600 };

async function many(page: Page): Promise<string[]> {
  await paste(
    page,
    [...Array(MANY).keys()].map((at) => picture(`${at}.png`)),
  );

  await untilTiles(page, MANY);

  const missing = await notDrawn(tilesOf(page).locator("img"));
  const strip = page.getByRole("group", { name: "Images" });

  const { shown, whole } = await strip.evaluate((element) => {
    return { shown: element.clientHeight, whole: element.scrollHeight };
  });

  await page.getByRole("button", { name: "Remove image 3", exact: true }).click();
  await untilTiles(page, MANY - 1);

  return [
    ...(missing === 0 ? [] : [`${missing} tiles show no picture`]),
    ...(shown <= ROWS_SHOWN && whole > shown ? [] : [`${whole} high, and ${shown} is shown`]),
  ];
}

async function broken(page: Page): Promise<string[]> {
  await page.getByPlaceholder("Message Fake agent").waitFor();
  await paste(page, [picture("broken.png", Buffer.from("no picture"))]);
  await page.getByText(BROKEN).waitFor();
  await untilTiles(page, 0);

  return [];
}

async function textWins(page: Page): Promise<string[]> {
  const isTaken = await paste(page, [picture("one.png")], "words");

  await settle(page);
  await untilTiles(page, 0);

  return isTaken ? ["the text beside a picture was not pasted"] : [];
}

async function perThread(page: Page): Promise<string[]> {
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
  await paste(page, [picture("one.png")]);
  await untilTiles(page, 1);
  await page.keyboard.press("Meta+n");
  await untilTiles(page, 0);
  await openThread(page);
  await untilTiles(page, 1);

  return [];
}

async function untilSent(page: Page): Promise<number> {
  const sent = page.locator('[data-kind="text"]').getByRole("img", { name: "Image 1" });

  return notDrawn(sent);
}

async function openThread(page: Page): Promise<void> {
  await page.locator("[data-row]").filter({ hasText: "think" }).first().click();
}

async function visit<Told>(
  browser: Browser,
  room: Room,
  run: (page: Page) => Promise<Told>,
): Promise<Told> {
  return inApp({ room }, async (app) => {
    const { page, close } = await openPage(browser, app);

    return run(page).finally(close);
  });
}

async function send(page: Page): Promise<number> {
  await paste(page, [picture("one.png", png(1000, 800))]);
  await untilTiles(page, 1);
  await say(page, "think");
  await untilIdle(page, "I clear both in the same place");
  await untilTiles(page, 0);

  return untilSent(page);
}

async function sentAndGone(browser: Browser): Promise<string[]> {
  const room = makeRoom();

  try {
    const first = await visit(browser, room, send);

    const again = await visit(browser, room, async (page) => {
      await openThread(page);

      return untilSent(page);
    });

    rmSync(join(room.data, "images"), { recursive: true });

    await visit(browser, room, async (page) => {
      await openThread(page);
      await page.getByText("Picture is gone").waitFor();
    });

    return first + again === 0 ? [] : ["a sent picture is not shown, now or after a restart"];
  } finally {
    removeRoom(room);
  }
}

function watchKeys(): void {
  const timed = window as unknown as Timed;

  timed.late = [];

  document.addEventListener(
    "keydown",
    () => {
      const pressed = performance.now();

      requestAnimationFrame(() => {
        requestAnimationFrame(() => timed.late.push(performance.now() - pressed));
      });
    },
    true,
  );
}

async function worstKey(page: Page): Promise<number> {
  await fieldOf(page).fill("");
  await page.evaluate(() => (window as unknown as Timed).late.splice(0));
  await page.keyboard.type("x".repeat(KEYS), { delay: BETWEEN_KEYS_MS });
  await settle(page);

  const typed = await fieldOf(page).inputValue();

  if (typed.length !== KEYS) {
    throw new Error(`${typed.length} letters of ${KEYS} were typed`);
  }

  return page.evaluate(() => Math.max(...(window as unknown as Timed).late));
}

async function pastedWhileTyping(page: Page): Promise<Late> {
  const without = await worstKey(page);
  const typing = worstKey(page);

  await page.waitForTimeout(BETWEEN_KEYS_MS * 10);
  await pasteHeld(page);

  const during = await typing;

  await page.getByText("Adding the image").waitFor({ state: "hidden", timeout: LONGEST_KEEP_MS });

  return { without, during };
}

async function large(page: Page): Promise<string[]> {
  const bytes = png(NOISE.width, NOISE.height, true);
  const isMeant = page.context().browser()?.browserType().name() === "webkit";
  const size = (bytes.length / 1e6).toFixed(1);
  const found: string[] = [];

  await holdFiles(page, [picture("noise.png", bytes)]);
  await page.evaluate(watchKeys);
  await fieldOf(page).focus();

  for (let time = 1; time <= TIMES; time += 1) {
    const { without, during } = await pastedWhileTyping(page);

    await untilTiles(page, time);
    found.push(`${Math.round(during)} ms at worst, ${Math.round(without)} ms without it`);

    if (!isMeant || during <= Math.max(LONGEST_KEY_MS, without + FRAME_MS)) {
      console.log(`      a key while ${size} MB are pasted: ${found.join("; ")}`);

      return [];
    }
  }

  return [`a key came late while ${size} MB were pasted: ${found.join("; ")}`];
}

const CASES: Case[] = [
  { name: "many pictures wrap and scroll, and one is removed", play: many },
  { name: "a broken picture is refused with a sentence", play: broken },
  { name: "text wins over a picture", play: textWins },
  { name: "each thread keeps its pictures", play: perThread },
];

export async function check(browser: Browser): Promise<string[]> {
  const sent = { name: "a sent picture", play: () => sentAndGone(browser) };
  const faults = await playAll(browser, [...CASES, sent]);
  const alone = await playAll(browser, [{ name: "a large picture", play: large }]);

  return [...faults, ...alone];
}
