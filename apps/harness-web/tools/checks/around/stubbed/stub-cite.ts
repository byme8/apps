import type { Browser, Locator } from "../../../../web/node_modules/@playwright/test";
import type { Intent } from "../../../../web/src/link/types";
import { REPLIES } from "../../../../web/test/fixtures/around";
import { hasFocus, playStubs, type Stage, type StubCase } from "../../support/stubbed";

const WIDE = { width: 1280, height: 800 };
const SMALLEST = { width: 480, height: 360 };
const FIRST = "The list keeps a height for each row.";

type Cite = Extract<Intent, { kind: "cite" }>;

const chipOf = ({ page }: Stage) => page.getByRole("button", { name: "Cite", exact: true });
const popupOf = ({ page }: Stage) => page.getByRole("dialog", { name: "Cite" });
const commentOf = ({ page }: Stage) => page.getByRole("textbox", { name: "Comment", exact: true });

function cites({ heard }: Stage): Cite[] {
  return heard().filter((intent) => intent.kind === "cite");
}

type End = [to: Locator, share: number];

async function drag({ page }: Stage, from: Locator, [to, share]: End): Promise<void> {
  const start = await from.boundingBox();
  const end = await to.boundingBox();

  if (!start || !end) {
    throw new Error("nothing to drag over");
  }

  await page.mouse.move(start.x + 2, start.y + 8);
  await page.mouse.down();
  await page.mouse.move(start.x + 40, start.y + 9, { steps: 4 });
  await page.mouse.move(end.x + end.width * share, end.y + end.height - 6, { steps: 8 });
  await page.mouse.up();
}

async function inReply(stage: Stage): Promise<void> {
  const { page, field, is } = stage;
  const chip = chipOf(stage);
  const comment = commentOf(stage);

  await page.getByText(FIRST).click({ clickCount: 3 });
  await is("chip after a triple click", () => chip.count(), 1);
  await page.mouse.click(700, 650);
  await is("a press elsewhere hides it", () => chip.count(), 0);
  await page.getByText(FIRST).click({ clickCount: 3 });
  await chip.click();
  await is("the comment has the focus", hasFocus(comment), true);
  await is("the chip is gone", () => chip.count(), 0);
  await comment.pressSequentially("Why");
  await comment.press("Shift+Enter");
  await comment.pressSequentially("so? ");
  await comment.press("Enter");

  await is("cited", () => cites(stage), [
    {
      kind: "cite",
      thread: 1,
      entry: 2,
      what: { kind: "reply", text: FIRST },
      comment: "Why\nso?",
    },
  ]);

  await is("the message has the focus", hasFocus(field), true);
  await is("nothing is selected", () => page.evaluate(() => String(getSelection())), "");
}

async function byKeys(stage: Stage): Promise<void> {
  const { page, field, button, is } = stage;

  await page.keyboard.press("Meta+k");
  await is("nothing selected, nothing opened", () => popupOf(stage).count(), 0);
  await drag(stage, page.getByText(FIRST), [page.getByText("rows above are not"), 0.95]);
  await page.keyboard.press("Meta+k");
  await commentOf(stage).press("Escape");
  await is("Escape cancels", () => popupOf(stage).count(), 0);
  await is("focus after Escape", hasFocus(field), true);
  await drag(stage, page.getByText(FIRST), [page.getByText("rows above are not"), 0.95]);
  await page.keyboard.press("Meta+k");
  await popupOf(stage).waitFor();
  await page.mouse.click(1200, 780);
  await is("a click outside cancels", () => popupOf(stage).count(), 0);
  await is("nothing cited", () => cites(stage).length, 0);
  await page.getByText(FIRST).click({ clickCount: 3 });
  await page.getByText(FIRST).click({ button: "middle", position: { x: 60, y: 10 } });
  await is("a middle click", () => popupOf(stage).count(), 1);
  await button("Add citation").click();
  await is("without a comment", () => cites(stage)[0]?.comment, "");
  await page.getByText(FIRST).click({ clickCount: 3 });
  await page.getByText("Done. I clear both.").click({ button: "middle" });
  await stage.stays("a middle click elsewhere", () => popupOf(stage).count(), 0);
}

async function acrossReplies(stage: Stage): Promise<void> {
  const { page } = stage;

  await drag(stage, page.getByText(FIRST), [page.getByText("Done. I clear both."), 0.95]);
  await stage.stays("no chip over two replies", () => chipOf(stage).count(), 0);
  await page.getByText("Why does the list jump?").click({ clickCount: 3 });
  await stage.stays("no chip in an own message", () => chipOf(stage).count(), 0);
}

async function follows(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const top = async () => Math.round((await chipOf(stage).boundingBox())?.y ?? -1);

  await page.getByText(FIRST).click({ clickCount: 3 });
  await chipOf(stage).waitFor();

  const before = await top();

  await page.mouse.move(240, 150);
  await page.mouse.wheel(0, 20);
  await is("it goes with the text", top, before - 20);
  await page.mouse.wheel(0, 300);
  await is("out of view", () => chipOf(stage).count(), 0);
  await page.mouse.wheel(0, -400);
  await is("in view again", () => chipOf(stage).count(), 1);
  tell({ kind: "picture", scope: { thread: 2, subAgent: null }, entries: [] });
  await is("another thread", () => chipOf(stage).count(), 0);
}

async function openDiff({ page }: Stage): Promise<void> {
  await page.getByRole("button", { name: /^Edit src/ }).click();
  await page.locator('[data-line="4"]').first().waitFor();
}

async function lines(stage: Stage): Promise<void> {
  const { page, field, is } = stage;
  const line = (words: string) => page.locator("[data-line]", { hasText: words });

  const cite = async (what: string, wanted: object): Promise<void> => {
    await is(`${what}: chip`, () => chipOf(stage).count(), 1);
    await page.keyboard.press("Meta+k");
    await commentOf(stage).press("Enter");

    await is(what, () => cites(stage).at(-1)?.what, {
      kind: "lines",
      path: "/list/src/list/scroll.rs",
      ...wanted,
    });

    await is(`${what}: closed`, () => popupOf(stage).count(), 0);
    await is(`${what}: the message has the focus`, hasFocus(field), true);
  };

  const both = "let row_2 = 2;\nlet row_3 = 3;\nlet third = 3;\nlet more = 4;";

  const upTo = "let row_2 = 2;\nlet row_3 = 3;\nlet third = 3;";

  await openDiff(stage);
  await line("let row_1 = 1;").dblclick({ position: { x: 20, y: 8 } });
  await cite("a word gives its line", { side: "new", first: 1, last: 1, text: "let row_1 = 1;" });
  await drag(stage, line("let row_2 = 2;"), [line("let more = 4;"), 0.1]);
  await cite("over the edge", { side: "new", first: 2, last: 4, text: both });
  await drag(stage, line("let more = 4;"), [line("let row_2 = 2;"), 0.02]);
  await cite("upwards", { side: "new", first: 2, last: 3, text: upTo });
  await line("let row_3 = 3;").dblclick({ position: { x: 20, y: 8 } });
  await cite("a removed one", { side: "old", first: 3, last: 3, text: "let row_3 = 3;" });
}

async function wholeDiff(stage: Stage): Promise<void> {
  const { page, is } = stage;
  const line = page.locator("[data-line]", { hasText: "let row_1 = 1;" });

  await openDiff(stage);
  await line.click();
  await page.waitForTimeout(200);
  await page.keyboard.press("Meta+a");
  await stage.stays("a selection by keys gives no chip", () => chipOf(stage).count(), 0);
  await page.keyboard.press("Meta+k");
  await commentOf(stage).press("Enter");

  await is(
    "the whole side",
    () => {
      const what = cites(stage).at(-1)?.what;

      return what?.kind === "lines" ? [what.side, what.first] : null;
    },
    ["new", 1],
  );
}

const CASES: StubCase[] = [
  { name: "in a reply", changes: REPLIES, look: WIDE, play: inReply },
  { name: "by keys and the middle button", changes: REPLIES, look: WIDE, play: byKeys },
  { name: "what cannot be cited", changes: REPLIES, look: WIDE, play: acrossReplies },
  { name: "the chip follows", changes: REPLIES, look: SMALLEST, play: follows },
  { name: "lines", changes: REPLIES, look: WIDE, play: lines },
  { name: "a whole diff", changes: REPLIES, look: WIDE, play: wholeDiff },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
