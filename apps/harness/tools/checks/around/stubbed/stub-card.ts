import type { Browser } from "../../../../web/node_modules/@playwright/test";
import { AROUND, BARE, DETAILS, HEAD } from "../../../../web/test/fixtures/around";
import { hasFocus, playStubs, type Stage, type StubCase } from "../../support/stubbed";

const WIDE = { width: 1280, height: 800 };
const MIDDLE = { width: 900, height: 700 };
const NARROW = { width: 639, height: 700 };
const SMALLEST = { width: 480, height: 360 };
const KEY = "Meta+Shift+b";

const cardOf = ({ page }: Stage) => page.getByRole("complementary", { name: "Thread details" });
const overOf = ({ page }: Stage) => page.getByRole("dialog", { name: "Thread details" });

function lastly({ heard }: Stage, kind: string) {
  return () => heard().findLast((intent) => intent.kind === kind) ?? null;
}

async function beside(stage: Stage): Promise<void> {
  const { page, button, is, tell } = stage;
  const card = cardOf(stage);
  const box = await card.boundingBox();
  const main = await page.locator("main").boundingBox();
  const column = await page.locator(".column").first().boundingBox();
  const gap = Math.round((box?.x ?? 0) - (column?.x ?? 0) - (column?.width ?? 0));

  await is("width", () => box?.width, 280);
  await is("from the right", () => (main?.width ?? 0) + (main?.x ?? 0) - (box?.x ?? 0) - 280, 12);
  await is("clear of the text", () => gap >= 32, true);

  await is("the card is watched", lastly(stage, "watchDetails"), {
    kind: "watchDetails",
    isSeen: true,
  });

  await page.keyboard.press(KEY);
  await is("the key hides", lastly(stage, "keepDetails"), { kind: "keepDetails", isShown: false });
  tell({ kind: "details", isHidden: true, details: DETAILS });
  await is("hidden", () => card.count(), 0);
  await is("not watched", lastly(stage, "watchDetails"), { kind: "watchDetails", isSeen: false });
  await button("Thread details").click();

  await is("the button shows", lastly(stage, "keepDetails"), {
    kind: "keepDetails",
    isShown: true,
  });
}

async function over(stage: Stage): Promise<void> {
  const { page, button, field, is } = stage;
  const card = overOf(stage);
  const toggle = button("Thread details");

  await is("closed at first", () => card.count(), 0);
  await field.click();
  await page.keyboard.press(KEY);
  await is("open", () => card.count(), 1);
  await is("it has the focus", hasFocus(card), true);
  await page.keyboard.press("Escape");
  await is("Escape closes", () => card.count(), 0);
  await is("the field has the focus again", hasFocus(field), true);
  await page.keyboard.press(KEY);
  await is("open again", () => card.count(), 1);
  await page.mouse.click(300, 400);
  await is("a click beside it closes", () => card.count(), 0);
  await is("the field has the focus after a click", hasFocus(field), true);
  await toggle.click();
  await is("the button opens", () => card.count(), 1);
  await toggle.click();
  await is("the button closes", () => card.count(), 0);
  await is("nothing is kept", lastly(stage, "keepDetails"), null);
}

async function one(stage: Stage): Promise<void> {
  const { page, is } = stage;
  const threads = page.getByTestId("threads-over");

  await page.keyboard.press(KEY);
  await is("card", () => overOf(stage).count(), 1);
  await page.keyboard.press("Meta+b");
  await is("the threads close the card", () => overOf(stage).count(), 0);
  await is("threads", () => threads.count(), 1);
  await page.keyboard.press(KEY);
  await is("the card closes the threads", () => threads.count(), 0);
  await is("card again", () => overOf(stage).count(), 1);
  await is("focus", hasFocus(overOf(stage)), true);
}

async function moves(stage: Stage): Promise<void> {
  const { page, is } = stage;

  await page.keyboard.press(KEY);
  await is("over", () => overOf(stage).count(), 1);
  await page.setViewportSize(WIDE);
  await is("beside", () => cardOf(stage).count(), 1);
  await page.setViewportSize(MIDDLE);
  await is("closed when it is narrow again", () => overOf(stage).count(), 0);
}

async function rows(stage: Stage): Promise<void> {
  const { page, button, is, heard } = stage;

  const pressed: [string | RegExp, object][] = [
    [/^Open the folder/, { kind: "openFolder", thread: 1 }],
    ["Settled. Bring back", { kind: "bringBack", thread: 1 }],
    ["Notes of “Release”", { kind: "openNotes", group: 1 }],
    [/Show the changes in Git$/, { kind: "openChanges", thread: 1 }],
    ["Open on GitHub", { kind: "openLink", url: "https://github.com/example/list" }],
    ["Started by “Thread finished”", { kind: "open", thread: 2 }],
  ];

  for (const [name, intent] of pressed) {
    await button(name).click();
    await is(String(name), () => heard().at(-1), intent);
  }

  await is("context", () => page.getByRole("meter").getAttribute("aria-valuenow"), "64");
}

async function onlyTells(stage: Stage): Promise<void> {
  const { button, is, tell } = stage;
  const card = cardOf(stage);

  await is("one that is gone", () => button(/^Started by/).count(), 0);
  await is("says it", () => card.getByText("Started by “A thread that is gone”").count(), 1);
  await is("no Git", () => button(/changes/).count(), 0);
  await is("None", () => card.getByText("None").count(), 1);
  await is("counts", () => card.getByText("9 done").count(), 1);
  await is("the list scrolls", () => card.locator("ul").evaluate((ul) => ul.clientHeight), 208);
  tell({ kind: "details", isHidden: false, details: BARE });
  await is("bare", () => card.getByRole("button").count(), 1);
}

async function subAgents(stage: Stage): Promise<void> {
  const { page, button, is } = stage;
  const first = button(/^Find it, working, 3 minutes \d+ seconds?, Context: 16,902 tokens$/);
  const second = button(/^Compare the totals/);

  await is("named", () => first.count(), 1);
  await is("counted", () => cardOf(stage).getByText("2 working").count(), 1);
  await first.focus();
  await page.keyboard.press("ArrowDown");
  await is("Down", hasFocus(second), true);
  await page.keyboard.press("ArrowUp");
  await is("Up", hasFocus(first), true);
  await page.keyboard.press("Enter");

  await is("Enter opens", lastly(stage, "show"), {
    kind: "show",
    scope: { thread: 1, subAgent: "a1" },
  });

  await first.hover();

  await is(
    "tip",
    () => page.locator('[data-slot="tooltip-popup"]').innerText(),
    "Find it\nExplore\nReads src/list/scroll.rs\nContext: 16,902 tokens",
  );
}

async function smallest(stage: Stage): Promise<void> {
  const { page, button, is } = stage;

  await button("Thread details").click();

  const box = await overOf(stage).boundingBox();

  await is("inside the window", () => (box?.y ?? 0) + (box?.height ?? 0) <= 360, true);
  await button(/^Write the notes/).click();
  await is("closed by opening", () => overOf(stage).count(), 0);

  await is("opened", lastly(stage, "show"), {
    kind: "show",
    scope: { thread: 1, subAgent: "a5" },
  });

  await button(/^Actions for/).click({ button: "right" });
  await is("title menu", () => page.getByRole("menuitem", { name: "Rename" }).count(), 1);
}

async function large(stage: Stage): Promise<void> {
  const { page, is, tell } = stage;
  const view = { kind: "waiting", text: "Opening" } as const;

  tell({ kind: "large", large: { number: 1, thread: 1, title: "A page", path: null, view } });
  await is("no card", () => cardOf(stage).count(), 0);
  await page.keyboard.press(KEY);
  await is("the key does nothing", lastly(stage, "keepDetails"), null);
  tell({ kind: "large", large: null });
  await is("back", () => cardOf(stage).count(), 1);
  tell({ kind: "head", head: { ...HEAD, unknownAgent: "x" } });
  await is("no button for an unknown agent", () => stage.button("Thread details").count(), 0);
}

const details = AROUND.details ?? [];

const CASES: StubCase[] = [
  { name: "beside", changes: details, look: WIDE, play: beside },
  { name: "over at 900", changes: details, look: MIDDLE, play: over },
  { name: "over at 639", changes: details, look: NARROW, play: over },
  { name: "one at a time", changes: details, look: NARROW, play: one },
  { name: "moves with the width", changes: details, look: MIDDLE, play: moves },
  { name: "rows", changes: details, look: WIDE, play: rows },
  { name: "only tells", changes: AROUND.told ?? [], look: WIDE, play: onlyTells },
  { name: "sub-agents", changes: details, look: WIDE, play: subAgents },
  { name: "smallest", changes: details, look: SMALLEST, play: smallest },
  { name: "large", changes: details, look: WIDE, play: large },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
