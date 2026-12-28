import type { Browser, Locator } from "../../../../web/node_modules/@playwright/test";
import { AROUND, REPLIES } from "../../../../web/test/fixtures/around";
import { TERMINAL } from "../../../../web/test/fixtures/terminal";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../../support/stubbed";

const REPLY = "The list keeps a height for each row.";
const PARENT = { thread: 2, title: "Plan", section: "list" };

function ofInputMethod(field: Locator, key: string): Promise<void> {
  return field.evaluate((element, pressed) => {
    const event = new KeyboardEvent("keydown", { key: pressed, bubbles: true, cancelable: true });

    Object.defineProperty(event, "keyCode", { value: 229 });
    element.dispatchEvent(event);
  }, key);
}

function sent({ heard }: Stage, kind: string): () => number {
  return () => heard().filter((intent) => intent.kind === kind).length;
}

async function inSearch(stage: Stage): Promise<void> {
  const field = stage.page.getByLabel("Search threads");

  await field.fill("list");
  await stage.is("searched", sent(stage, "search"), 1);
  await ofInputMethod(field, "Escape");
  await stage.stays("the search", valueOf(field), "list");
  await field.press("Escape");
  await stage.is("the search after Escape", valueOf(field), "");
}

async function inFinder(stage: Stage): Promise<void> {
  const field = stage.page.getByRole("combobox", { name: "Move under…" });

  await field.waitFor();
  await ofInputMethod(field, "Enter");
  await stage.stays("chosen while composing", sent(stage, "choose"), 0);
  await field.press("Enter");
  await stage.is("chosen", sent(stage, "choose"), 1);
}

async function inComment(stage: Stage): Promise<void> {
  const field = stage.page.locator("[data-comment]").first();

  await field.click();
  await ofInputMethod(field, "Escape");
  await stage.stays("the comment has the focus", hasFocus(field), true);
  await field.press("Escape");
  await stage.is("the message has the focus", hasFocus(stage.field), true);
}

async function afterShell(stage: Stage): Promise<void> {
  const { page, field, heard, is } = stage;
  const shell = page.getByRole("textbox", { name: "Terminal" });

  await field.click();
  await shell.focus();
  await page.getByText("I clear both.").click({ clickCount: 2 });
  await page.keyboard.type("so");
  await is("the message", valueOf(field), "so");

  await is(
    "typed in the shell",
    () => heard().filter((one) => one.kind === "terminal" && one.act.kind === "type").length,
    0,
  );
}

async function menuOfCite(stage: Stage): Promise<void> {
  const { page, is } = stage;
  const comment = page.getByRole("textbox", { name: "Comment", exact: true });

  await page.getByText(REPLY).click({ clickCount: 3 });
  await page.keyboard.press("Meta+k");
  await comment.pressSequentially("why");
  await comment.click({ button: "right" });
  await is("menus", () => page.getByRole("menu").count(), 1);
  await page.getByRole("menuitem", { name: "Select all" }).click();
  await is("the field is still there", valueOf(comment), "why");
  await page.keyboard.type("so");
  await is("the comment", valueOf(comment), "so");
}

const FINDER: StubCase["changes"] = [
  { kind: "dialog", dialog: { kind: "parents", number: 1, offered: [PARENT] } },
];

const CASES: StubCase[] = [
  { name: "an input method in the search", play: inSearch },
  { name: "an input method in Move under", changes: FINDER, play: inFinder },
  { name: "an input method in a comment", changes: AROUND["citations"] ?? [], play: inComment },
  { name: "letters after the shell", changes: TERMINAL["open"] ?? [], play: afterShell },
  { name: "the menu of the comment to cite", changes: REPLIES, play: menuOfCite },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
