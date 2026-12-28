import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { Change, View } from "../../../web/src/link/types";
import { next } from "../../../web/test/fixtures";
import { ACTION_ENDED_MS, effects, expected, onStage, type Stage } from "../support/pages/stage";

const HEARD_MS = 700;
const BETWEEN_SAVES_MS = 30;
const SWAPPED_MS = 1_000;
const DOWN = 900;
const FIELD_Y = 122;
const PLAIN = { x: 330, y: 300, width: 60, height: 60 };

function opened(view: View | null): Change {
  const large = { number: 7, thread: 1, title: "Build time", path: "/list/build.html" };

  return { kind: "large", large: view && { ...large, view } };
}

function version(at: number): Change {
  return opened({ kind: "document", address: `/page/version-${at}`, note: null });
}

function places(said: string[]): number[] {
  return said.filter((line) => line.startsWith("at ")).map((line) => Number(line.slice(3)));
}

function watch(page: Page, pictures: Buffer[]): () => Promise<void> {
  let isWatching = true;

  const look = async (): Promise<void> => {
    while (isWatching) {
      pictures.push(await page.screenshot({ clip: PLAIN }));
    }
  };

  const looking = look();

  return () => {
    isWatching = false;

    return looking;
  };
}

async function saves({ page, intents, said, send }: Stage): Promise<string[]> {
  send(next(2, version(1)));
  await page.waitForTimeout(HEARD_MS);
  await page.mouse.click(PLAIN.x, PLAIN.y);
  await page.mouse.wheel(0, DOWN);
  await page.waitForTimeout(HEARD_MS);

  const usual = await page.screenshot({ clip: PLAIN });
  const pictures: Buffer[] = [];
  const end = 10 * BETWEEN_SAVES_MS + SWAPPED_MS;

  const watching = watch(page, pictures);

  for (let at = 2; at <= 11; at += 1) {
    send(next(at + 1, version(at)));
    await page.waitForTimeout(BETWEEN_SAVES_MS);
  }

  await page.waitForTimeout(end);
  await watching();

  const frames = page.frames().filter((frame) => frame.url().includes("/page/version"));
  const changed = pictures.filter((picture) => !picture.equals(usual)).length;

  await page.keyboard.press("Escape");
  await page.waitForTimeout(HEARD_MS);

  return [
    ...expected(
      "versions left",
      frames.map((one) => new URL(one.url()).pathname),
      ["/page/version-11"],
    ),
    ...expected("the place after ten saves", places(said).at(-1), DOWN),
    ...expected(`pictures of ${pictures.length} that show another thing`, changed, 0),
    ...expected("Escape in a version that came later", effects(intents()), ["closeLarge"]),
  ];
}

async function offers({ page, intents, send }: Stage): Promise<string[]> {
  send(next(2, version(1)));
  await page.waitForTimeout(ACTION_ENDED_MS);
  await page.mouse.click(PLAIN.x, FIELD_Y);
  await page.keyboard.type("words");
  await page.keyboard.press("Enter");
  await page.waitForTimeout(HEARD_MS);

  return expected("an offer", effects(intents()), ["from the large view"]);
}

async function begs({ page, intents, said, send }: Stage): Promise<string[]> {
  send(next(2, opened({ kind: "document", address: "/page/hostile", note: null })));
  await page.waitForTimeout(ACTION_ENDED_MS);
  await page.mouse.move(PLAIN.x, PLAIN.y);
  await page.mouse.wheel(0, 40);
  await page.waitForTimeout(HEARD_MS);
  await page.keyboard.type("letters", { delay: 100 });
  await page.waitForTimeout(HEARD_MS);

  return [
    ...expected("what stands in the box", effects(intents()).join(""), "letters"),
    ...expected(
      "keys",
      said.filter((line) => line.startsWith("stolen")),
      [],
    ),
  ];
}

async function buttons({ page, intents, send }: Stage): Promise<string[]> {
  const url = "http://localhost:4173/";
  const opener = page.getByRole("button", { name: "Open large" });
  const press = (name: string) => page.getByRole("button", { name, exact: true }).click();

  await opener.focus();
  await page.keyboard.press("Enter");
  send(next(2, opened({ kind: "waiting", text: "Waiting for localhost:4173" })));
  await page.getByText("Waiting for").waitFor();
  send(next(3, opened({ kind: "site", url, address: "/page/usual" })));
  await press("Reload");
  await press("Open in browser");
  send(next(4, opened({ kind: "refused", text: "localhost:4173 does not answer", url })));
  await press("Open in browser");

  const box = page.getByRole("textbox", { name: "Message" });

  await box.click();
  await page.keyboard.type("green");
  await page.keyboard.press("Escape");
  await page.waitForTimeout(HEARD_MS);
  await page.getByRole("button", { name: "Back to conversation" }).focus();
  await page.keyboard.press("Enter");
  send(next(5, opened(null)));
  await page.waitForTimeout(HEARD_MS);

  const isBack = await opener.evaluate((button) => button === document.activeElement);

  return [
    ...expected("buttons", effects(intents()), [
      "openPage",
      "reloadLarge",
      "openSiteOutside",
      "openSiteOutside",
      "green",
      "closeLarge",
    ]),
    ...expected("the focus is back where the view was opened", isBack, true),
  ];
}

const CASES: [string, string[], (stage: Stage) => Promise<string[]>][] = [
  ["ten saves", [], saves],
  ["an offer", [], offers],
  ["a page that begs", [], begs],
  ["buttons", ["usual"], buttons],
];

export async function check(browser: Browser): Promise<string[]> {
  const found = CASES.map(async ([name, pages, play]) => {
    const faults = await onStage(browser, pages, play);

    return faults.map((fault) => `${name}: ${fault}`);
  });

  return (await Promise.all(found)).flat();
}
