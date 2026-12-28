import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, type Start, untilIdle } from "../app";
import { panelOf, settle, untilFocused } from "../support/acting";
import { cite, citedIn, is, sentTo, stackOf, thought, WIDE } from "../support/around";
import { type Case, playAll } from "../support/cases";
import { inRoom, messageOf, withPage } from "../support/threads";

const THOUGHT = "I clear both in the same place, so that they cannot differ again.";
const SLOW: Start = { env: { HARNESS_FAKE_OPEN_MS: "4000" } };

function sentAs(comment: string, text: string): string {
  const cited = `**Citation 1**, from a reply of Fake agent:\n\n> ${THOUGHT}\n\n${comment}`;

  return `${cited}\n\n**Message:**\n\n${text}`;
}

function button(page: Page, name: string): Locator {
  return page.getByRole("button", { name, exact: true });
}

function bubbles(page: Page): Promise<string[]> {
  return page
    .getByRole("region", { name: /waiting/ })
    .getByRole("listitem")
    .allInnerTexts();
}

async function queued(page: Page): Promise<string[]> {
  await thought(page);
  await say(page, "permissions");
  await panelOf(page).waitFor();
  await cite(page, THOUGHT, "Why?");
  await messageOf(page).fill("think");
  await button(page, "Queue").click();

  return [
    ...(await is("the box after it", () => stackOf(page).count(), 0)),
    ...(await waits(page, "think")),
  ];
}

function waits(page: Page, text: string): Promise<string[]> {
  return is(
    "what waits",
    async () => (await bubbles(page)).map((one) => one.split(/\n+/).slice(0, 2)),
    [[text, "1 citation"]],
  );
}

async function sentAfter(page: Page, { room }: App, wanted: string): Promise<string[]> {
  await button(page, "Send next").click();
  await untilIdle(page, "I clear both in the same place");

  const sent = page.locator('[data-kind="text"]').getByRole("group", { name: "Citations" });

  return [
    ...(await is("the text the agent gets", () => sentTo(room).at(-1), wanted)),
    ...(await is("the sent message", () => citedIn(sent), ["Citation 1, Reply"])),
  ];
}

async function editedInPlace(page: Page, app: App): Promise<string[]> {
  const faults = await queued(page);
  const field = page.getByRole("textbox", { name: "Waiting message" });

  await button(page, "Edit waiting message 1").click();

  faults.push(
    ...(await is("all of it is edited", () => field.inputValue(), sentAs("Why?", "think"))),
  );

  const isAtEnd = (): Promise<boolean> =>
    field.evaluate((one) => one.scrollHeight - one.clientHeight - one.scrollTop < 2);

  faults.push(...(await is("the caret can be seen", isAtEnd, true)));
  await page.keyboard.press("Escape");
  faults.push(...(await waits(page, "think")));
  await button(page, "Edit waiting message 1").click();
  await untilFocused(page, "Waiting message");
  await page.keyboard.type(" fast");
  await page.keyboard.press("Enter");
  faults.push(...(await waits(page, "think fast")));
  await button(page, "Stop").click();
  await page.getByText("1 waiting, held").waitFor();

  return [...faults, ...(await sentAfter(page, app, sentAs("Why?", "think fast")))];
}

async function steered(page: Page, app: App): Promise<string[]> {
  const faults = await queued(page);

  await button(page, "Steer waiting message 1 now").click();

  const sent = page.locator('[data-kind="text"]').getByRole("group", { name: "Citations" });

  faults.push(...(await is("in the turn", () => citedIn(sent), ["Citation 1, Reply"])));
  await button(page, "Stop").click();
  await page.getByText("1 waiting, held").waitFor();

  return [
    ...faults,
    ...(await is("it leaves the conversation", () => sent.count(), 0)),
    ...(await waits(page, "think")),
    ...(await sentAfter(page, app, sentAs("Why?", "think"))),
  ];
}

async function removed(page: Page): Promise<string[]> {
  const faults = await queued(page);

  await button(page, "Remove waiting message 1").click();

  return [...faults, ...(await is("nothing waits", () => bubbles(page), []))];
}

async function takenBack(page: Page): Promise<string[]> {
  await button(page, "Stop").click();
  await stackOf(page).waitFor();

  const comment = page.getByRole("textbox", { name: "Comment on Reply" });

  return [
    ...(await is("the text", () => messageOf(page).inputValue(), "think\nand more")),
    ...(await is("the comment", () => comment.inputValue(), "Why?")),
    ...(await is("the conversation", () => page.getByText("Stopped").count(), 0)),
  ];
}

async function whileItStarts(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room, look: WIDE }, async (page) => {
      await thought(page);
      await cite(page, THOUGHT, "Why?");
      await messageOf(page).fill("think");
      await settle(page);

      return [];
    });

    const again = { ...SLOW, room, folder: null, look: WIDE };

    const second = await withPage(browser, again, async (page) => {
      await stackOf(page).waitFor();
      await button(page, "Send").click();
      await stackOf(page).waitFor({ state: "detached" });
      await messageOf(page).pressSequentially("and more");

      return takenBack(page);
    });

    return [...first, ...second];
  });
}

async function overRestart(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room, look: WIDE }, queued);

    const second = await withPage(
      browser,
      { room, folder: null, look: WIDE },
      async (page, app) => {
        await page.getByText("1 waiting, held").waitFor();

        return [
          ...(await waits(page, "think")),
          ...(await sentAfter(page, app, sentAs("Why?", "think"))),
        ];
      },
    );

    return [...first, ...second];
  });
}

const CASES: Case[] = [
  { name: "edited while it waits", look: WIDE, play: editedInPlace },
  { name: "steered and not read", look: WIDE, play: steered },
  { name: "removed", look: WIDE, play: removed },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const [started, kept] = await Promise.all([whileItStarts(browser), overRestart(browser)]);

  return [
    ...played,
    ...started.map((fault) => `stopped while the agent starts: ${fault}`),
    ...kept.map((fault) => `waiting over a restart: ${fault}`),
  ];
}
