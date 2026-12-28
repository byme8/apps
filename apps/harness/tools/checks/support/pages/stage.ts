import type { Browser, Page } from "../../../../web/node_modules/@playwright/test";
import type { Intent, Row } from "../../../../web/src/link/types";
import { said, whole } from "../../../../web/test/fixtures";
import { serveBatch } from "../../stub";
import { DOCUMENTS } from "./documents";

export type Stage = {
  page: Page;
  intents: () => Intent[];
  said: string[];
  send: Awaited<ReturnType<typeof serveBatch>>["send"];
  corner: (at: number) => Promise<{ x: number; y: number }>;
};

type Play = (stage: Stage) => Promise<string[]>;

const VIEW = { viewport: { width: 1000, height: 800 } };
const LOADED_MS = 1_000;

export const ACTION_ENDED_MS = 5_500;

function pageRow(name: string): Row {
  return { kind: "page", title: name, height: 300, address: `/page/${name}`, source: null };
}

export async function onStage(browser: Browser, pages: string[], play: Play): Promise<string[]> {
  const rows = [said("Two pages"), ...pages.map(pageRow)];
  const stub = await serveBatch(whole(1, { rows }), "", { pages: DOCUMENTS });
  const page = await browser.newPage(VIEW);
  const told: string[] = [];

  page.on("console", (line) => told.push(line.text()));

  try {
    await page.goto(stub.address);
    await page.waitForTimeout(LOADED_MS);

    const intents = (): Intent[] => stub.heard as Intent[];

    const corner = async (at: number) => {
      const box = await page.locator("iframe").nth(at).boundingBox();

      await page.waitForTimeout(ACTION_ENDED_MS);

      return { x: (box?.x ?? 0) + 4, y: (box?.y ?? 0) + 4 };
    };

    return await play({ page, intents, said: told, send: stub.send, corner });
  } finally {
    await page.close();
    await stub.stop();
  }
}

export function effects(intents: Intent[]): string[] {
  let text = "";

  return intents.flatMap((intent) => {
    if (intent.kind === "typed") {
      const lines = intent.text.slice(text.length).split("\n");

      text = intent.text;

      return lines.filter((line) => line !== "");
    }

    if (intent.kind === "openLink") {
      return [intent.url];
    }

    return ["pageMeasured", "again"].includes(intent.kind) ? [] : [intent.kind];
  });
}

export function expected(what: string, found: unknown, wanted: unknown): string[] {
  const is = JSON.stringify(found);
  const should = JSON.stringify(wanted);

  return is === should ? [] : [`${what}: ${is} instead of ${should}`];
}
