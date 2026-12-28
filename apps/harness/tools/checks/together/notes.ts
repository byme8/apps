import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { settle, untilFocused } from "../support/acting";
import { choose, differs, rowNamed } from "../support/together/acting";
import { buildTree, dialogOf, overRestart, PLAN, press, tellAll } from "../support/together/real";
import { inRoom, openThread, withPage } from "../support/threads";

const QUIT = "ControlOrMeta+q";
const SAVE = "ControlOrMeta+Enter";
const GOAL = "Goal: **no new dependencies**";
const THEIRS = "Goal: **ship on Friday**";
const SENT = "Sent the notes of “Release” to Fake agent.";
const ENDED = "Told Fake agent that the earlier group notes no longer count.";
const TIP_MS = 900;
const SENT_MS = 400;

const fieldOf = (page: Page) => dialogOf(page).getByRole("textbox", { name: "Notes" });

async function open(page: Page): Promise<string> {
  await choose(page, "Release", "Notes…");
  await untilFocused(page, "Notes");

  return fieldOf(page).inputValue();
}

async function writes(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await open(page);

  const save = dialogOf(page).getByRole("button", { name: "Save" });
  const { x = 0, y = 0, width = 0 } = (await save.boundingBox()) ?? {};

  await page.mouse.move(x + width / 2, y + 8);
  await page.waitForTimeout(TIP_MS);

  const tips = await page.locator('[data-slot="tooltip-popup"]').allInnerTexts();

  await page.keyboard.type(GOAL);
  await page.keyboard.press("Enter");
  await page.keyboard.type("Ask before a release.");
  await page.keyboard.press(SAVE);
  await dialogOf(page).waitFor({ state: "hidden" });

  return [
    ...faults,
    ...differs("the tip of a disabled Save", tips.length, 1),
    ...differs("it names the keys", /^Save \((Cmd|Ctrl)\+Enter\)$/.test(tips[0] ?? ""), true),
  ];
}

async function sent(page: Page): Promise<string[]> {
  const text = await open(page);

  await page.keyboard.press("Escape");
  await dialogOf(page).waitFor({ state: "hidden" });
  await openThread(page, "Columns");
  await say(page, "context");
  await page.getByRole("button", { name: SENT }).click();

  const document = await page.getByRole("document", { name: "Group notes" }).innerText();

  await page.getByText("I got no context.").or(page.getByText(GOAL)).first().waitFor();

  const answer = await page.getByTestId("conversation").innerText();

  await choose(page, "Columns", "Move to", "Folder group");
  await say(page, "context");
  await page.getByText(ENDED, { exact: true }).waitFor();

  await choose(page, "Release", "Delete…");

  const asked = await dialogOf(page).innerText();

  await press(page, "Delete");
  await rowNamed(page, "Release").waitFor({ state: "detached" });

  return [
    ...differs("the kept notes", text, `${GOAL}\nAsk before a release.`),
    ...differs("the opened line", document.includes("no new dependencies"), true),
    ...differs("what the agent got", answer.includes(GOAL), true),
    ...differs("the question", asked.includes("Its 5 threads stay and go back"), true),
  ];
}

async function overAReload(page: Page): Promise<string> {
  await open(page);
  await page.keyboard.type("Half a thought");
  await page.waitForTimeout(SENT_MS);
  await page.reload();
  await fieldOf(page).waitFor();

  return fieldOf(page).inputValue();
}

async function closes(page: Page, app: App): Promise<string[]> {
  const faults = await buildTree(page);
  const kept = await overAReload(page);

  await fieldOf(page).focus();
  await page.keyboard.press("End");
  await page.keyboard.type("!");
  await page.keyboard.press(QUIT);
  await app.hear("refuse_quit");
  await page.getByText("Your changes are not saved.").waitFor();
  await untilFocused(page, "Keep editing");
  await page.keyboard.press("Enter");
  await untilFocused(page, "Notes");

  const after = await fieldOf(page).inputValue();

  await page.keyboard.press("Escape");
  await dialogOf(page).getByRole("button", { name: "Discard" }).click();
  await dialogOf(page).waitFor({ state: "hidden" });

  const text = await open(page);

  await page.keyboard.press("Escape");
  await dialogOf(page).waitFor({ state: "hidden" });
  await page.keyboard.press(QUIT);

  return [
    ...faults,
    ...differs("the text after a reload", kept, "Half a thought"),
    ...differs("the text after the refused quit", after, "Half a thought!"),
    ...differs("the notes after Discard", text, ""),
    ...differs("the end", await app.ended, 0),
  ];
}

function meanwhile(isMine: boolean): (page: Page) => Promise<string[]> {
  return async (page) => {
    const faults = await buildTree(page);

    await say(page, "notes-later real");
    await open(page);
    await page.keyboard.type("Mine");
    await page.getByRole("document", { name: "Their notes" }).waitFor();

    const line = await dialogOf(page).getByRole("status").innerText();
    const isDisabled = await dialogOf(page).getByRole("button", { name: "Save" }).isDisabled();
    const step = isMine ? "Keep mine" : "Use theirs";

    await dialogOf(page).getByRole("button", { name: step }).click();
    await untilFocused(page, "Notes");
    await settle(page);

    const chosen = await fieldOf(page).inputValue();

    if (isMine) {
      await page.keyboard.press(SAVE);
    } else {
      await page.keyboard.press("Escape");
    }

    await dialogOf(page).waitFor({ state: "hidden" });

    return [
      ...faults,
      ...differs("whose", line, `“${PLAN}” changed these notes while you were writing:`),
      ...differs("Save while both are shown", isDisabled, true),
      ...differs("the field", chosen, isMine ? "Mine" : THEIRS),
      ...differs("the notes", await open(page), isMine ? "Mine" : THEIRS),
    ];
  };
}

async function limits(page: Page): Promise<string[]> {
  const faults = await buildTree(page);
  const save = dialogOf(page).getByRole("button", { name: "Save" });

  await open(page);
  await fieldOf(page).fill("n".repeat(14_999));

  const below = await dialogOf(page).getByText("of 16,000").count();

  await fieldOf(page).fill("n".repeat(16_000));
  await dialogOf(page).getByText("16,000 of 16,000 characters", { exact: true }).waitFor();

  const isAllowed = await save.isEnabled();

  await fieldOf(page).fill("n".repeat(16_001));
  await dialogOf(page).getByText("Shorten the text to save it.").waitFor();
  await page.keyboard.press(SAVE);
  await settle(page);

  return [
    ...faults,
    ...differs("the count below 15,000", below, 0),
    ...differs("Save at the limit", isAllowed, true),
    ...differs("Save above it", await save.isDisabled(), true),
    ...differs("the dialog", await dialogOf(page).count(), 1),
  ];
}

async function byAgent(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await say(page, "notes-write");
  await untilIdle(page, "notes-write");
  await settle(page);

  const text = await open(page);

  await page.keyboard.press("Escape");
  await dialogOf(page).waitFor({ state: "hidden" });
  await say(page, "notes-old");
  await page.getByRole("button", { name: "Change the notes of “Release”, failed" }).waitFor();

  return [
    ...faults,
    ...differs("the notes", text, "Goal: no new dependencies\nAsk before a release."),
    ...differs("refused ones", await open(page), text),
  ];
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  const alone = (play: (page: Page, app: App) => Promise<string[]>) => (used: Browser) => {
    return inRoom((room) => withPage(used, { room }, play));
  };

  return tellAll(browser, [
    { name: "over a restart", play: (used) => overRestart(used, { before: writes, after: sent }) },
    { name: "leaving", play: alone(closes) },
    { name: "keep mine", play: alone(meanwhile(true)) },
    { name: "use theirs", play: alone(meanwhile(false)) },
    { name: "the limits", play: alone(limits) },
    { name: "an agent writes", play: alone(byAgent) },
  ]);
}
