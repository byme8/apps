import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { AROUND } from "../../../../web/test/fixtures/around";
import { PAGES } from "../../../../web/test/fixtures/pages";
import { TOGETHER } from "../../../../web/test/fixtures/together";
import { playStubs, type Stage, type StubCase } from "../../support/stubbed";

const OUTSIDE = { x: 30, y: 30 };

function sent({ heard }: Stage, kind: string): () => number {
  return () => heard().filter((intent) => intent.kind === kind).length;
}

async function largeOverRun(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;

  tell(...(PAGES["refused"] ?? []));
  await page.getByRole("region", { name: "A page" }).getByRole("button").first().focus();
  await page.keyboard.press("Escape");
  await is("closed", sent(stage, "closeLarge"), 1);
  await stage.stays("back to the thread", sent(stage, "show"), 0);
  tell({ kind: "large", large: null });
  await page.getByText("localhost:4173 does not answer").waitFor({ state: "detached" });
  await page.keyboard.press("Escape");
  await is("then back to the thread", sent(stage, "show"), 1);
}

async function dragOut(stage: Stage): Promise<void> {
  const { page, is } = stage;
  const box = await page.getByRole("alertdialog").boundingBox();

  if (!box) {
    throw new Error("no dialog");
  }

  const inside = { x: box.x + 40, y: box.y + 30 };

  await page.mouse.move(inside.x, inside.y);
  await page.mouse.down();
  await page.mouse.move(OUTSIDE.x, OUTSIDE.y, { steps: 5 });
  await page.mouse.up();
  await stage.stays("after a drag", sent(stage, "decide"), 0);
  await page.mouse.click(OUTSIDE.x, OUTSIDE.y);
  await is("after a press outside", sent(stage, "decide"), 1);
}

const CASES: StubCase[] = [
  { name: "a large view over a sub-agent", changes: AROUND["sub-agent"] ?? [], play: largeOverRun },
  { name: "a drag out of a dialog", changes: TOGETHER["settle"] ?? [], play: dragOut },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
