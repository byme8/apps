import type { Browser } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { box } from "../../../web/test/fixtures/message-box";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

const NAMES = ["review", "compact", "preview", "clear", "план", "init", "help", "cost", "doctor"];
const FIRST = 0;
const SECOND = 1;

const COMMANDS: Change = {
  kind: "commands",
  commands: NAMES.map((name) => {
    return { name, description: `About ${name}`, hint: name === "review" ? "[branch]" : null };
  }),
};

function rowsOf({ page }: Stage): () => Promise<string[]> {
  return async () => {
    const texts = await page.getByRole("option").allInnerTexts();

    return texts.map((text) => text.replaceAll(/\s+/g, " ").trim());
  };
}

function litOf({ page }: Stage): () => Promise<string> {
  return async () => {
    const lit = page.getByRole("option", { selected: true });

    return (await lit.count()) === 1 ? ((await lit.innerText()).split("\n")[0] ?? "") : "";
  };
}

function sentBy({ heard }: Stage): () => string[] {
  return () => heard().flatMap((intent) => (intent.kind === "send" ? [intent.text] : []));
}

async function commands(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  await field.click();
  await page.keyboard.type("/");
  await is("all", async () => (await rowsOf(stage)()).length, NAMES.length);
  await page.keyboard.type("RE");
  await is("filtered", rowsOf(stage), ["/review About review", "/preview About preview"]);
  await page.keyboard.press("ArrowDown");
  await is("the lit row", litOf(stage), "/preview");
  await page.keyboard.press("ArrowDown");
  await is("the lit row at the end", litOf(stage), "/preview");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");
  await is("the field", valueOf(field), "/review ");
  await is("the hint", () => page.getByText("[branch]").count(), 1);
  await is("the list", rowsOf(stage), []);
  await is("nothing is sent", sentBy(stage), []);
  await page.keyboard.type("src");
  await is("no hint with words", () => page.getByText("[branch]").count(), 0);
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["/review src"]);
}

async function otherWays(stage: Stage): Promise<void> {
  const { page, field, tell, is } = stage;

  await field.click();
  await page.keyboard.type("/ПЛ");
  await is("in any case", rowsOf(stage), ["/план About план"]);
  await page.keyboard.press("Tab");
  await is("the field", valueOf(field), "/план ");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("/add");
  await is("none", rowsOf(stage), []);
  tell({ kind: "commands", commands: [{ name: "added", description: "", hint: null }] });
  await is("added later", rowsOf(stage), ["/added"]);
  await page.getByRole("option").click();
  await is("the field after a click", valueOf(field), "/added ");
  await is("the focus", hasFocus(field), true);
}

async function closed(stage: Stage): Promise<void> {
  const { page, field, is } = stage;

  await field.click();
  await page.keyboard.type("/rev");
  await is("the list", async () => (await rowsOf(stage)()).length, 2);
  await page.keyboard.press("Escape");
  await is("after Escape", rowsOf(stage), []);
  await is("the text", valueOf(field), "/rev");
  await page.keyboard.type("i");
  await is("a letter opens it", async () => (await rowsOf(stage)()).length, 2);
  await page.getByTestId("conversation").click({ position: { x: 20, y: 20 } });
  await is("after a click outside", rowsOf(stage), []);
  await is("the text after it", valueOf(field), "/revi");
  await field.focus();
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["/revi"]);
}

async function unknown(stage: Stage): Promise<void> {
  await stage.field.click();
  await stage.page.keyboard.type("/nobody knows");
  await stage.page.keyboard.press("Enter");
  await stage.is("sent", sentBy(stage), ["/nobody knows"]);
}

function searches({ acts }: Stage): () => (string | number)[][] {
  return () =>
    acts().flatMap((act) => (act.kind === "searchFiles" ? [[act.number, act.typed]] : []));
}

type Given = { number: number; paths?: string[]; isReading?: boolean; isCapped?: boolean };

function files({ number, paths = [], isReading = false, isCapped = false }: Given): Change {
  const state = isReading ? "reading" : "ready";

  return { kind: "foundFiles", found: { number, state, paths, isCapped } };
}

async function found(stage: Stage): Promise<void> {
  const { page, field, tell, is } = stage;

  await field.click();
  await page.keyboard.type("Глянь @");
  await is("asked", searches(stage), [[1, ""]]);
  tell(files({ number: 1, isReading: true }));
  await is("reading", () => page.getByRole("status").getByText("Reading files").count(), 1);
  await page.keyboard.press("Enter");
  await is("Enter waits", sentBy(stage), []);
  tell(files({ number: 1, paths: ["src/rows.ts", "docs/звіт за рік.txt"], isCapped: true }));
  await is("the rows", rowsOf(stage), ["rows.ts src", "звіт за рік.txt docs"]);
  await is("capped", () => page.getByText("Only the first 50,000 files are listed").count(), 1);
  await page.keyboard.type("звіт");
  await is("asked again", () => searches(stage)().at(-1), [5, "звіт"]);
  tell(files({ number: 3, paths: ["late.ts"] }));
  tell(files({ number: 5, paths: ["docs/звіт за рік.txt"] }));
  await is("the rows of the last question", rowsOf(stage), ["звіт за рік.txt docs"]);
  await page.keyboard.press("Enter");
  await is("the field", valueOf(field), 'Глянь @"docs/звіт за рік.txt" ');
  await page.keyboard.type("і виправ");
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ['Глянь @"docs/звіт за рік.txt" і виправ']);
}

async function second(stage: Stage): Promise<void> {
  const { page, field, tell, is } = stage;

  await field.click();
  await page.keyboard.type("Ask @ro");
  tell(files({ number: 3, paths: ["src/rows.ts", "rose.ts"] }));
  await is("the rows", async () => (await rowsOf(stage)()).length, 2);
  await page.getByRole("option").nth(SECOND).click();
  await is("picked by click", valueOf(field), "Ask @rose.ts ");
  await page.keyboard.type("@ro");
  tell(files({ number: 6 }));
  await is("none", () => page.getByText("No files match").count(), 1);
  tell(files({ number: 6, paths: ["src/rows.ts"] }));
  await page.getByRole("option").nth(FIRST).waitFor();
  await page.keyboard.press("Escape");
  await is("closed", rowsOf(stage), []);
  await page.keyboard.press("Enter");
  await is("sent", sentBy(stage), ["Ask @rose.ts @ro"]);
}

const CHANGES = [box({ canSend: true }), COMMANDS];

const CASES: StubCase[] = [
  { name: "commands", changes: CHANGES, play: commands },
  { name: "other ways", changes: CHANGES, play: otherWays },
  { name: "closed", changes: CHANGES, play: closed },
  { name: "unknown", changes: CHANGES, play: unknown },
  { name: "files", changes: CHANGES, play: found },
  { name: "second file", changes: CHANGES, play: second },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
