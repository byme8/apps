import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { composed } from "../../../web/test/fixtures";
import { box, OWN, ONE } from "../../../web/test/fixtures/message-box";
import { holdData, letDataIn } from "../support/carrier/late";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

type Way = "before its end" | "after its end";

const WAYS: Way[] = ["before its end", "after its end"];
const KEYS = ["Enter", "Tab", "ArrowDown", "ArrowUp", "Escape"];
const BY_THE_INPUT_METHOD = 229;

const COMMANDS: Change = {
  kind: "commands",
  commands: ["review", "compact"].map((name) => ({ name, description: "", hint: null })),
};

function sentBy({ heard }: Stage): () => string[] {
  return () => heard().flatMap((intent) => (intent.kind === "send" ? [intent.text] : []));
}

async function confirm(page: Page, key: string, way: Way): Promise<boolean> {
  const isComposing = way === "before its end";

  return page.evaluate(
    (made) => {
      const target = document.activeElement;
      const event = new KeyboardEvent("keydown", { ...made, bubbles: true, cancelable: true });

      Object.defineProperty(event, "keyCode", { value: made.keyCode });

      if (!made.isComposing) {
        target?.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
        target?.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
      }

      return target?.dispatchEvent(event) ?? false;
    },
    { key, isComposing, keyCode: BY_THE_INPUT_METHOD },
  );
}

async function inField(stage: Stage): Promise<void> {
  const { page, field, is, stays } = stage;
  const lit = page.getByRole("option", { selected: true });

  await field.click();
  await page.keyboard.type("/");
  await is("the lit row", () => lit.innerText(), "/review");

  for (const way of WAYS) {
    for (const key of KEYS) {
      await is(`${key} ${way} is left to the web view`, () => confirm(page, key, way), true);
    }
  }

  await is("the lit row after it", () => lit.innerText(), "/review");
  await is("the text", valueOf(field), "/");
  await page.keyboard.press("Escape");
  await stays("sent", sentBy(stage), []);
  await page.keyboard.press("Enter");
  await is("sent by the next Enter", sentBy(stage), ["/"]);
}

async function inPicker({ page, button, acts, is, stays }: Stage): Promise<void> {
  await button(/^Options/).click();

  const search = page.getByRole("textbox", { name: "Search models" });

  await is("the search has the focus", hasFocus(search), true);
  await page.keyboard.type("small");
  await is("the search", valueOf(search), "small");
  await is("found", () => page.getByRole("option", { name: "Small" }).count(), 1);

  for (const way of WAYS) {
    await confirm(page, "Enter", way);
  }

  await stays("picked", acts, []);
  await page.keyboard.press("Enter");

  await is("picked by the next Enter", acts, [
    { kind: "setOption", option: "model", worth: { kind: "choice", value: "small" } },
  ]);
}

async function composerOf(page: Page) {
  const session = await page.context().newCDPSession(page);

  return {
    end: (text: string) => session.send("Input.insertText", { text }),
    compose: (text: string) => {
      const { length } = text;
      const selection = { selectionStart: length, selectionEnd: length };

      return session.send("Input.imeSetComposition", { text, ...selection });
    },
  };
}

async function beforeTheData({ page, field, button, is, stays }: Stage): Promise<void> {
  const { compose, end } = await composerOf(page);

  await field.click();
  await compose("に");
  await is("the options before the data", () => button(/^Options/).count(), 0);
  await letDataIn(page);
  await button(/^Options/).waitFor();
  await compose("にほ");
  await stays("while composing", valueOf(field), "にほ");
  await end("日本");
  await is("the text after it", valueOf(field), "kept\n日本");
}

async function byTheEngine(stage: Stage): Promise<void> {
  const { page, field, tell, is } = stage;
  const { compose, end } = await composerOf(page);

  await field.click();
  await compose("に");
  await compose("にほ");
  tell(composed(2, "", { number: 2, text: "back" }));
  await page.waitForTimeout(300);
  await is("while composing", valueOf(field), "にほ");
  await end("日本");
  await is("the front after it", valueOf(field), "back\n日本");
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["back\n日本"]);
}

const CHANGES: Change[] = [
  box({ canSend: true }),
  COMMANDS,
  { kind: "options", options: { ...ONE, own: OWN } },
];

export function check(browser: Browser): Promise<string[]> {
  const engine: StubCase[] = [
    { name: "by the engine", changes: CHANGES, play: byTheEngine },
    {
      name: "before the first data",
      changes: [...CHANGES, composed(1, "kept")],
      look: { before: holdData },
      play: beforeTheData,
    },
  ];

  const isChromium = browser.browserType().name() === "chromium";

  return playStubs(browser, [
    { name: "message", changes: CHANGES, play: inField },
    { name: "picker", changes: CHANGES, play: inPicker },
    ...(isChromium ? engine : []),
  ]);
}
