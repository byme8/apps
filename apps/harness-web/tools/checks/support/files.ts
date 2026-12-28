import { randomBytes } from "node:crypto";
import { crc32, deflateSync } from "node:zlib";

import type { Locator, Page } from "../../../web/node_modules/@playwright/test";

export type Made = { name: string; type: string; base64: string };
type Holding = Window & { held?: DataTransfer };

const SIGNATURE = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
const DEPTH_AND_COLOUR = Buffer.from([8, 2, 0, 0, 0]);
const PARTS_OF_COLOUR = 3;
const LONGEST_WAIT_MS = 10_000;
const LOOK_AGAIN_MS = 50;

function chunk(name: string, data: Buffer): Buffer {
  const body = Buffer.concat([Buffer.from(name), data]);
  const length = Buffer.alloc(4);
  const sum = Buffer.alloc(4);

  length.writeUInt32BE(data.length);
  sum.writeUInt32BE(crc32(body));

  return Buffer.concat([length, body, sum]);
}

export function png(width: number, height: number, isNoise = false): Buffer {
  const size = Buffer.alloc(8);
  const bytes = width * PARTS_OF_COLOUR;

  size.writeUInt32BE(width);
  size.writeUInt32BE(height, 4);

  const row = (): Buffer => {
    const colours = isNoise ? randomBytes(bytes) : Buffer.alloc(bytes, 90);

    return Buffer.concat([Buffer.alloc(1), colours]);
  };

  const rows = Buffer.concat(Array.from({ length: height }, row));

  return Buffer.concat([
    SIGNATURE,
    chunk("IHDR", Buffer.concat([size, DEPTH_AND_COLOUR])),
    chunk("IDAT", deflateSync(rows, { level: 1 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

export function picture(name: string, bytes = png(80, 60)): Made {
  return { name, type: "image/png", base64: bytes.toString("base64") };
}

export async function holdFiles(page: Page, files: Made[], text = ""): Promise<void> {
  await page.locator("[data-row]").first().waitFor();

  await page.evaluate(
    ({ all, words }) => {
      const held = new DataTransfer();

      for (const { name, type, base64 } of all) {
        const bytes = Uint8Array.from(atob(base64), (letter) => letter.charCodeAt(0));

        held.items.add(new File([bytes], name, { type }));
      }

      if (words !== "") {
        held.setData("text/plain", words);
      }

      (window as Holding).held = held;
    },
    { all: files, words: text },
  );
}

export function pasteHeld(page: Page): Promise<boolean> {
  return fieldOf(page).evaluate((field) => {
    const clipboardData = (window as Holding).held ?? null;
    const told = { bubbles: true, cancelable: true, clipboardData };

    return !field.dispatchEvent(new ClipboardEvent("paste", told));
  });
}

export async function paste(page: Page, files: Made[], text = ""): Promise<boolean> {
  await holdFiles(page, files, text);

  return pasteHeld(page);
}

export function fieldOf(page: Page): Locator {
  return page.getByRole("textbox", { name: "Message", exact: true });
}

export function tilesOf(page: Page): Locator {
  return page.getByRole("group", { name: "Images" }).getByRole("group", { name: /^Image \d+$/ });
}

export async function untilTiles(page: Page, count: number): Promise<void> {
  const end = Date.now() + LONGEST_WAIT_MS;
  let found = -1;

  await page.getByText("Adding the image").waitFor({ state: "hidden" });

  while (found !== count && Date.now() < end) {
    found = await tilesOf(page).count();
    await page.waitForTimeout(LOOK_AGAIN_MS);
  }

  if (found !== count) {
    throw new Error(`${found} pictures are in the box and not ${count}`);
  }
}

export async function notDrawn(images: Locator): Promise<number> {
  await images.first().waitFor();

  return images.evaluateAll(async (all) => {
    const drawn = all.map((one) => (one as HTMLImageElement).decode().then(() => true));
    const settled = await Promise.allSettled(drawn);

    return settled.filter(({ status }) => status === "rejected").length;
  });
}
