import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import quotes from "../../../web/test/cite/quotes.json";
import { pictured } from "../support/pictured";
import { playStubs, type Stage } from "../support/stubbed";
import { said } from "../../../web/test/fixtures";

type Piece = (typeof quotes)[number];
type Ends = { from: string; to: string } | null;

function select(page: Page, entry: number, ends: Ends): Promise<void> {
  return page.evaluate(
    ([key, wanted]) => {
      const reply = document.querySelector(`[data-entry="${key}"] [data-reply]`);

      if (!reply) {
        throw new Error("no reply");
      }

      const range = new Range();
      const walker = document.createTreeWalker(reply, NodeFilter.SHOW_TEXT);
      let isStarted = false;

      range.selectNodeContents(reply);

      for (let node = walker.nextNode(); wanted && node; node = walker.nextNode()) {
        const text = node.nodeValue ?? "";
        const start = isStarted ? 0 : text.indexOf(wanted.from);

        if (!isStarted && start >= 0) {
          range.setStart(node, start);
          isStarted = true;
        }

        const end = isStarted ? text.indexOf(wanted.to, start) : -1;

        if (end >= 0) {
          range.setEnd(node, end + wanted.to.length);
          break;
        }
      }

      getSelection()?.removeAllRanges();
      getSelection()?.addRange(range);
    },
    [entry, ends] as const,
  );
}

async function citedAs({ page, heard }: Stage, entry: number, ends: Ends): Promise<string> {
  const before = heard().length;

  await select(page, entry, ends);
  await page.keyboard.press("ControlOrMeta+k");
  await page.getByRole("textbox", { name: "Comment", exact: true }).press("Enter");
  await page.getByRole("dialog", { name: "Cite" }).waitFor({ state: "detached" });
  await page.waitForTimeout(20);

  const cited = heard()
    .slice(before)
    .find(({ kind }) => kind === "cite");

  return cited?.kind === "cite" ? cited.what.text : "(nothing)";
}

async function playPiece(stage: Stage, { text, whole, parts }: Piece, at: number): Promise<void> {
  const entry = at + 2;

  stage.tell(
    { kind: "entry", entry: { key: entry, row: said(text) } },
    { kind: "order", keys: [entry] },
  );

  await stage.page.locator(`[data-entry="${entry}"] [data-reply]`).waitFor();
  await stage.page.waitForTimeout(60);

  const found = await citedAs(stage, entry, null);

  await stage.is(JSON.stringify(text), () => found, whole);

  for (const { from, to, quote } of parts) {
    const part = await citedAs(stage, entry, { from, to });

    await stage.is(`${from} to ${to} of ${JSON.stringify(text)}`, () => part, quote);
  }
}

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, [
    {
      name: "the same quotes as the old view",
      batch: pictured({
        kind: "picture",
        scope: { thread: 1, subAgent: null },
        entries: [{ key: 1, row: said("Hello.") }],
      }),
      play: async (stage) => {
        for (const [at, piece] of quotes.entries()) {
          await playPiece(stage, piece, at);
        }
      },
    },
  ]);
}
