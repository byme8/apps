import type { Browser } from "../../../web/node_modules/@playwright/test";
import { box } from "../../../web/test/fixtures/message-box";
import { caretOf, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

type Key = { press: string; from: number; at: [number, number]; text?: string };

const TEXT = "one two three\nfour five six\nseven eight";
const LINE = TEXT.indexOf("\n");
const NEXT = LINE + 1;
const LAST = TEXT.lastIndexOf("\n") + 1;
const FIVE = TEXT.indexOf("five");
const END = TEXT.length;
const LINES = 12;
const PAGE = 8;

const ON_MAC: Key[] = [
  { press: "Alt+ArrowLeft", from: FIVE + 4, at: [FIVE, FIVE] },
  { press: "Alt+ArrowRight", from: FIVE, at: [FIVE + 4, FIVE + 4] },
  { press: "Alt+Shift+ArrowLeft", from: FIVE + 4, at: [FIVE, FIVE + 4] },
  { press: "Alt+Shift+ArrowRight", from: FIVE, at: [FIVE, FIVE + 4] },
  { press: "Meta+ArrowLeft", from: FIVE, at: [NEXT, NEXT] },
  { press: "Meta+ArrowRight", from: FIVE, at: [LAST - 1, LAST - 1] },
  { press: "Meta+Shift+ArrowLeft", from: FIVE, at: [NEXT, FIVE] },
  { press: "Meta+ArrowUp", from: FIVE, at: [0, 0] },
  { press: "Meta+ArrowDown", from: FIVE, at: [END, END] },
  { press: "Meta+Shift+ArrowDown", from: FIVE, at: [FIVE, END] },
  { press: "Control+a", from: FIVE, at: [NEXT, NEXT] },
  { press: "Control+e", from: FIVE, at: [LAST - 1, LAST - 1] },
  { press: "Control+b", from: FIVE, at: [FIVE - 1, FIVE - 1] },
  { press: "Control+f", from: FIVE, at: [FIVE + 1, FIVE + 1] },
  { press: "Control+p", from: NEXT, at: [0, 0] },
  { press: "Control+n", from: 0, at: [NEXT, NEXT] },
  { press: "Meta+a", from: FIVE, at: [0, END] },
  {
    press: "Meta+Backspace",
    from: FIVE,
    at: [NEXT, NEXT],
    text: TEXT.slice(0, NEXT) + TEXT.slice(FIVE),
  },
  {
    press: "Alt+Backspace",
    from: FIVE + 4,
    at: [FIVE, FIVE],
    text: TEXT.slice(0, FIVE) + TEXT.slice(FIVE + 4),
  },
];

const EVERYWHERE: Key[] = [
  { press: "ArrowLeft", from: FIVE, at: [FIVE - 1, FIVE - 1] },
  { press: "ArrowUp", from: NEXT, at: [0, 0] },
  { press: "Shift+ArrowDown", from: 0, at: [0, NEXT] },
];

const KEYS = process.platform === "darwin" ? [...EVERYWHERE, ...ON_MAC] : EVERYWHERE;

function put({ field }: Stage, text: string, caret: number): Promise<void> {
  return field.evaluate(
    (element, now) => {
      const held = element as HTMLTextAreaElement;

      held.focus();
      held.select();
      document.execCommand("insertText", false, now.text);
      held.setSelectionRange(now.caret, now.caret);
    },
    { text, caret },
  );
}

async function moves(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  for (const { press, from, at, text = TEXT } of KEYS) {
    await put(stage, TEXT, from);
    await page.keyboard.press(press);
    await is(`${press}, the caret`, () => caretOf(field), at);
    await is(`${press}, the text`, valueOf(field), text);
  }
}

async function pages(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  const rows = Array.from({ length: LINES }, (_, at) =>
    String.fromCharCode("a".charCodeAt(0) + at),
  );

  const at = (line: number): number => line * 2;

  await put(stage, rows.join("\n"), at(10));
  await page.keyboard.press("PageUp");
  await is("PageUp", () => caretOf(field), [at(10 - PAGE), at(10 - PAGE)]);
  await page.keyboard.press("Shift+PageDown");
  await is("Shift+PageDown", () => caretOf(field), [at(10 - PAGE), at(10)]);
  await page.keyboard.press("PageDown");
  await is("PageDown past the end", async () => (await caretOf(field))[1], rows.join("\n").length);
}

async function lines(stage: Stage): Promise<void> {
  const { page, field, is } = stage;
  const clipboard = (): Promise<string> => page.evaluate(() => navigator.clipboard.readText());

  await put(stage, TEXT, FIVE);
  await page.keyboard.press("ControlOrMeta+c");
  await is("copied", clipboard, "four five six\n");
  await is("the caret stays", () => caretOf(field), [FIVE, FIVE]);
  await is("the text stays", valueOf(field), TEXT);
  await page.keyboard.press("ControlOrMeta+x");
  await is("the text without the line", valueOf(field), "one two three\nseven eight");
  await page.keyboard.press("ControlOrMeta+v");
  await is("pasted", valueOf(field), TEXT);
  await page.keyboard.press("ControlOrMeta+z");
  await is("undone", async () => (await field.inputValue()) !== TEXT, true);
  await page.keyboard.press("ControlOrMeta+Shift+z");
  await is("done again", valueOf(field), TEXT);
  await put(stage, TEXT, FIVE);
  await page.keyboard.press("Shift+ArrowRight");
  await page.keyboard.press("ControlOrMeta+c");
  await is("a selection is copied alone", async () => (await clipboard()).length, 1);
}

const READY = [box({ canSend: true })];

const CASES: StubCase[] = [
  { name: "caret", changes: READY, play: moves },
  { name: "pages", changes: READY, play: pages },
];

const ALONE: StubCase[] = [{ name: "lines", changes: READY, play: lines }];

export async function check(browser: Browser): Promise<string[]> {
  return [...(await playStubs(browser, CASES)), ...(await playStubs(browser, ALONE))];
}
