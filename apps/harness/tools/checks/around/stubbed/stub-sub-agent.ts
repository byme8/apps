import type { Browser } from "../../../../web/node_modules/@playwright/test";
import type { Change } from "../../../../web/src/link/types";
import { AROUND, subAgent } from "../../../../web/test/fixtures/around";
import { permission, said } from "../../../../web/test/scenes";
import { hasFocus, playStubs, type Stage, type StubCase } from "../../support/stubbed";

const WIDE = { width: 1280, height: 800 };
const SMALLEST = { width: 480, height: 360 };
const BACK = { kind: "show", scope: { thread: 1, subAgent: null } };
const LONG = Array.from({ length: 60 }, (_, at) => said(`Step ${at + 1} of the run.`));

const THREAD: Change[] = [
  { kind: "run", foot: null },
  {
    kind: "picture",
    scope: { thread: 1, subAgent: null },
    entries: [{ key: 1, row: said("Back in the thread.") }],
  },
];

const viewOf = ({ page }: Stage) => page.getByRole("region", { name: "Sub-agent" });

function lastShow({ heard }: Stage) {
  return () => heard().findLast(({ kind }) => kind === "show") ?? null;
}

async function shows(stage: Stage): Promise<void> {
  const { page, field, button, is, tell } = stage;
  const view = viewOf(stage);
  const quiet = "A sub-agent takes no messages. Write to the thread instead.";

  await is("focus", hasFocus(view), true);
  await is("no message box", () => field.count(), 0);
  await is("name", () => view.getByRole("heading", { name: "Find it" }).count(), 1);
  await is("about", () => view.getByText(/^Working · 3m \d\ds · 16k tokens · Explore$/).count(), 1);
  await is("foot", () => view.getByText(quiet).count(), 1);

  await is("the open row", () => button(/^Find it, working/).getAttribute("aria-current"), "true");

  await view.getByText("The list keeps the heights").dblclick();
  await is("no chip here", () => page.getByRole("button", { name: "Cite" }).count(), 0);
  await page.keyboard.press("Meta+k");
  await is("no field here", () => page.getByRole("dialog", { name: "Cite" }).count(), 0);
  await page.keyboard.press("Escape");
  await is("Escape", lastShow(stage), BACK);
  tell(...THREAD);
  await is("the message has the focus", hasFocus(field), true);
  await is("the view is gone", () => view.count(), 0);
}

async function byButton(stage: Stage): Promise<void> {
  await stage.button("Back to the thread").click();
  await stage.is("the button", lastShow(stage), BACK);
}

async function scrolls(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const scroller = page.locator('[data-testid="conversation"] > *').first();
  const top = () => scroller.evaluate((one) => Math.round(one.scrollTop));

  const left = () => {
    return scroller.evaluate((one) => one.scrollHeight - one.clientHeight - one.scrollTop < 2);
  };

  tell(subAgent("a1", ...LONG));
  await stage.stays("at its end", left, true);

  const end = await top();

  await page.keyboard.press("ArrowUp");
  await is("Up", async () => end - (await top()), 40);
  await page.keyboard.press("ArrowDown");
  await is("Down", left, true);
  await page.keyboard.press("PageUp");
  await is("PageUp", async () => end - (await top()) > 300, true);
  await page.keyboard.press("PageDown");
  await is("PageDown", left, true);
  await page.keyboard.press("Home");
  await is("Home", top, 0);
  tell({ kind: "entry", entry: { key: 61, row: said("More.") } });
  tell({ kind: "order", keys: Array.from({ length: 61 }, (_, at) => at + 1) });
  await stage.stays("it stays at the start", top, 0);
  await page.keyboard.press("End");
  await is("End", left, true);
  tell({ kind: "entry", entry: { key: 62, row: said("The very last.") } });
  tell({ kind: "order", keys: Array.from({ length: 62 }, (_, at) => at + 1) });
  await is("it follows", () => page.getByText("The very last.").isVisible(), true);
  await is("at the end again", left, true);
}

async function asks(stage: Stage): Promise<void> {
  const { page, button, is, tell } = stage;
  const words = "Waiting for your permission. Answer it in the thread.";
  const quiet = { status: null, activity: null, preparing: null, trouble: null };
  const both = [permission(7, 1, "Allow the first?"), permission(1, 1, "Allow the second?")];
  const work = { ...quiet, phase: "working", inTurn: true } as const;

  tell({
    kind: "standing",
    standing: { agent: "Fake agent", folder: "/list", ...work, requests: both },
  });

  await button(words).click();
  await is("leads back", lastShow(stage), BACK);
  tell(...THREAD);
  await is("its request", () => page.getByText("Request 2 of 2").count(), 1);
  await is("the question", () => page.getByText("Allow the second?").count(), 1);
}

async function silent(stage: Stage): Promise<void> {
  const view = viewOf(stage);
  const words = "Fake agent did not report what this one did.";

  await stage.is("foot", () => view.getByText(words).count(), 1);
  await stage.is("about", () => view.getByText("Failed · 3m 12s").count(), 1);
}

const run = AROUND["sub-agent"] ?? [];

const CASES: StubCase[] = [
  { name: "shows", changes: run, look: WIDE, play: shows },
  { name: "back by the button", changes: run, look: SMALLEST, play: byButton },
  { name: "scrolls", changes: run, look: WIDE, play: scrolls },
  { name: "asks", changes: AROUND["sub-agent-asks"] ?? [], look: WIDE, play: asks },
  { name: "silent", changes: AROUND["sub-agent-silent"] ?? [], look: WIDE, play: silent },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
