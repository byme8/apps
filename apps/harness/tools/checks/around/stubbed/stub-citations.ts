import { NO_PARTS } from "../../../../web/src/link/applyParts";
import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { AROUND, CITED, REPLIES } from "../../../../web/test/fixtures/around";
import { permission } from "../../../../web/test/scenes";
import { hasFocus, playStubs, type Stage, type StubCase } from "../../support/stubbed";

const WIDE = { width: 1280, height: 800 };
const SMALLEST = { width: 480, height: 360 };

async function cards(stage: Stage): Promise<void> {
  const { page, field, button, is, heard, tell } = stage;
  const first = page.getByRole("textbox", { name: "Comment on Reply" });
  const second = page.getByRole("textbox", { name: "Comment on scroll.rs:2" });
  const told = () => heard().filter(({ kind }) => ["comment", "send", "uncite"].includes(kind));

  tell({ kind: "messageBox", messageBox: { ...NO_PARTS.messageBox, canSend: true } });
  await is("stack", () => page.getByRole("group", { name: /^Citation \d/ }).count(), 2);
  await first.press("Meta+ArrowDown");
  await first.pressSequentially(" Now");

  await is("sent soon", () => told().at(-1), {
    kind: "comment",
    thread: 1,
    citation: 1,
    text: "Why both? Now",
  });

  tell({ kind: "citations", citations: CITED });
  await stage.stays("an older echo changes nothing", () => first.inputValue(), "Why both? Now");
  await field.fill("Go on");
  await second.pressSequentially("ok");
  await second.press("Enter");
  await is("Enter goes to the message", hasFocus(field), true);
  await field.press("Enter");

  await is("the comment goes before Send", () => told().slice(-2), [
    { kind: "comment", thread: 1, citation: 2, text: "ok" },
    { kind: "send", thread: 1, composed: 1, text: "Go on" },
  ]);

  await button("Remove citation 1").click();
  await is("X", () => told().at(-1), { kind: "uncite", thread: 1, citation: 1 });
  tell({ kind: "citations", citations: [] });
  await is("none left", () => page.getByRole("group", { name: "Citations" }).count(), 0);
}

async function many(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const stack = page.getByRole("group", { name: "Citations" });
  const quote = "A line of it.\n".repeat(12);
  const all = [1, 2, 3].map((id) => ({ id, source: "Reply", isCode: false, quote, comment: "" }));

  tell({ kind: "citations", citations: all });

  const share = async (): Promise<boolean> => {
    const own = (await stack.boundingBox())?.height ?? 0;
    const other = (await page.getByTestId("conversation").boundingBox())?.height ?? 0;

    return Math.abs(own - Math.max(64, (own + other) / 2)) < 3;
  };

  await is("half of the height", share, true);
  await is("the last one is seen", () => page.getByText("Reply").last().isVisible(), true);

  await is(
    "the box is inside",
    async () => {
      const box = await stage.field.boundingBox();

      return box !== null && box.y + box.height < 360;
    },
    true,
  );
}

async function question(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const comment = page.getByRole("textbox", { name: "Comment on Reply" });
  const options = [{ label: "Columns", description: "", preview: null }];
  const asked = { header: "Layout", text: "Which layout?", isMultiple: false, options };
  const questions = [{ ...asked, picked: [], isOther: false, typed: "" }];
  const quiet = { status: null, activity: null, preparing: null, trouble: null };
  const work = { ...quiet, phase: "working", inTurn: true } as const;
  const ask = { kind: "questions", questions, isReady: false } as const;

  await comment.focus();

  tell({
    kind: "standing",
    standing: {
      agent: "Fake agent",
      folder: "/list",
      ...work,
      requests: [{ ...permission(1, 1, ""), ask }],
    },
  });

  await is("it arrives folded", () => page.getByText("Which layout?").count(), 1);
  await is("the comment keeps the focus", hasFocus(comment), true);
}

async function context(stage: Stage): Promise<void> {
  const { page, button, is } = stage;
  const line = button(/^Sent 96 earlier/);

  await is("sent cards", () => page.getByRole("group", { name: /^Citation 1, Reply/ }).count(), 2);
  await is("a plain note", () => button(/was cleared here/).count(), 0);
  await line.click();
  await is("open", () => line.getAttribute("aria-expanded"), "true");
  await is("entries", () => page.getByText("Entries 1 to 22 · Compacted").count(), 1);
  await is("one", () => page.getByText("Entry 96 · Word for word").count(), 1);
  await is("writer", () => page.getByText(/written by a small model\.$/).count(), 1);
  await line.click();
  await is("closed", () => line.getAttribute("aria-expanded"), "false");
}

async function preparing(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const words = "Compacting the conversation for Fake agent";
  const line = page.getByRole("status").filter({ hasText: words });
  const standing = { agent: "Fake agent", folder: "/list", inTurn: true };
  const rest = { status: null, trouble: null, requests: [], phase: "working" as const };

  tell({ kind: "standing", standing: { ...standing, ...rest, preparing: words } });
  await is("told", () => line.isVisible(), true);
  tell({ kind: "standing", standing: { ...standing, ...rest, preparing: null } });
  await is("gone", () => line.count(), 0);
}

const cited = AROUND.citations ?? [];
const told = AROUND.context ?? [];

const CASES: StubCase[] = [
  { name: "cards", changes: cited, look: WIDE, play: cards },
  { name: "many cards", changes: cited, look: SMALLEST, play: many },
  { name: "a question while a comment is typed", changes: cited, look: WIDE, play: question },
  { name: "context and sent citations", changes: told, look: WIDE, play: context },
  { name: "preparing", changes: REPLIES, look: WIDE, play: preparing },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
