import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { composed, said, whole } from "../../../web/test/fixtures";
import { box } from "../../../web/test/fixtures/message-box";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

const READY = [box({ canSend: true })];
const MANY = 40;
const MOST_LINES = 8;

function sentBy({ heard }: Stage): () => string[] {
  return () => heard().flatMap((intent) => (intent.kind === "send" ? [intent.text] : []));
}

async function entered(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  await field.click();
  await page.keyboard.type("one");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("two");
  await is("the field", valueOf(field), "one\ntwo");
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["one\ntwo"]);
  await is("the field after it", valueOf(field), "");
  await is("the focus", hasFocus(field), true);
}

async function clicked(stage: Stage): Promise<void> {
  const { page, field, button, is } = stage;

  await field.click();
  await page.keyboard.type("by click");
  await button("Send").click();
  await is("sent", sentBy(stage), ["by click"]);
  await is("the focus", hasFocus(field), true);
}

async function blank(stage: Stage): Promise<void> {
  const { page, field, button, is, stays } = stage;

  await field.click();
  await page.keyboard.type("  ");
  await page.keyboard.press("Shift+Enter");
  await is("Send can be pressed", () => button("Send").isEnabled(), false);
  await page.keyboard.press("Enter");
  await stays("sent", sentBy(stage), []);
}

async function notReady(stage: Stage): Promise<void> {
  const { page, field, tell, is, stays } = stage;

  await field.click();
  await page.keyboard.type("later");
  await page.keyboard.press("Enter");
  await stays("sent while it cannot be", sentBy(stage), []);
  await is("the field", valueOf(field), "later");
  tell(...READY);
  await is("Send can be pressed", () => stage.button("Send").isEnabled(), true);
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["later"]);
}

async function grows({ page, field, is }: Stage): Promise<void> {
  const sizes: number[] = [];
  const height = (): Promise<number> => field.evaluate(({ clientHeight }) => clientHeight);
  const line = await field.evaluate((element) => parseFloat(getComputedStyle(element).lineHeight));

  await field.click();

  for (let lines = 1; lines <= MOST_LINES + 4; lines += 1) {
    sizes.push(Math.round((await height()) / line));
    await page.keyboard.press("Shift+Enter");
  }

  const wanted = sizes.map((_, at) => Math.min(Math.max(at + 1, 2), MOST_LINES));

  await is("lines high", () => sizes, wanted);

  await is(
    "the end is in view",
    () => field.evaluate((held) => held.scrollHeight - held.clientHeight - held.scrollTop < 2),
    true,
  );
}

async function refused(stage: Stage): Promise<void> {
  const { page, field, heard, tell, is } = stage;

  await field.click();
  await page.keyboard.type("first");
  await page.keyboard.press("Enter");
  await page.keyboard.type("next");
  tell(composed(2, "first", { number: 2, text: "first" }));
  await is("the field", valueOf(field), "first\nnext");
  await page.keyboard.type("!");
  await is("typed at the caret", valueOf(field), "first\nnext!");

  await is(
    "kept by the core",
    () =>
      heard()
        .flatMap((intent) => (intent.kind === "typed" ? [intent.text] : []))
        .at(-1),
    "first\nnext!",
  );
}

async function undone({ page, field, tell, acts, is }: Stage): Promise<void> {
  await field.click();
  await page.keyboard.type("see here");

  for (let step = 0; step < "here".length; step += 1) {
    await page.keyboard.press("ArrowLeft");
  }

  tell(box({ canSend: true, inserts: [{ number: 1, text: "@src/a.ts" }] }));
  await is("the insert", valueOf(field), "see @src/a.ts here");

  await is(
    "told",
    () => acts().flatMap((act) => (act.kind === "inserted" ? [act.typed.text] : [])),
    ["see @src/a.ts here"],
  );

  for (let step = 0; step < 4 && (await field.inputValue()) !== ""; step += 1) {
    await page.keyboard.press("ControlOrMeta+z");
  }

  await is("all undone", valueOf(field), "");

  for (let step = 0; step < 4; step += 1) {
    await page.keyboard.press("ControlOrMeta+Shift+z");
  }

  await is("all done again", valueOf(field), "see @src/a.ts here");
}

function gapUnderLast(page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const view = document.querySelector('[data-testid="conversation"]');
    const field = document.querySelector('textarea[aria-label="Message"]');

    view?.scrollTo(0, view.scrollHeight);

    const last = [...document.querySelectorAll("[data-entry]")].map((entry) => {
      return entry.getBoundingClientRect().bottom;
    });

    return Math.max(...last) < (field?.getBoundingClientRect().top ?? 0);
  });
}

async function lastRow({ page, field, is }: Stage): Promise<void> {
  await field.click();

  for (let lines = 0; lines < MOST_LINES; lines += 1) {
    await page.keyboard.press("Shift+Enter");
  }

  await is("the last row stands free of the box", () => gapUnderLast(page), true);
}

const LONG = whole(1, { rows: Array.from({ length: MANY }, (_, at) => said(`Row ${at}`)) }, []);

const CASES: StubCase[] = [
  { name: "Enter", changes: READY, play: entered },
  { name: "click", changes: READY, play: clicked },
  { name: "blank", changes: READY, play: blank },
  { name: "not ready", play: notReady },
  { name: "lines", changes: READY, play: grows },
  { name: "refused", changes: READY, play: refused },
  { name: "undo", changes: READY, play: undone },
  { name: "last row", batch: { ...LONG, changes: [...LONG.changes, ...READY] }, play: lastRow },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
