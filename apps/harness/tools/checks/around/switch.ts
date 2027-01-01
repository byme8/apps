import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, say, untilIdle } from "../app";
import { panelOf, settle } from "../support/acting";
import {
  controlOf,
  is,
  shows,
  openOptions,
  pickModel,
  SECOND,
  showAgent,
  sentTo,
  stackOf,
  cite,
  thought,
  WIDE,
} from "../support/around";
import { type Case, playAll } from "../support/cases";
import { paste, picture, untilTiles } from "../support/files";
import { inRoom, messageOf, newThread, openThread, withPage } from "../support/threads";

const THOUGHT = "I clear both in the same place";
const REFUSED = "Second fake agent does not take images. Remove them, or pick another agent.";
const BUSY = "Can be picked when Fake agent has finished.";
const START = { start: SECOND, look: WIDE };

async function context(page: Page): Promise<string> {
  const before = await page.locator("[data-reply] pre").count();

  await say(page, "context");
  await page.locator("[data-reply] pre").nth(before).waitFor();
  await untilIdle(page, "earlier_conversation");

  return (await page.locator("[data-reply] pre").nth(before).textContent()) ?? "";
}

async function all(page: Page): Promise<string[]> {
  await thought(page);
  await pickModel(page, "Second Wide");

  const told = await context(page);

  return [
    ...(await is("the second gets all", () => told.includes(THOUGHT), true)),
    ...(await is("and who said it", () => told.includes("Fake agent:"), true)),
  ];
}

async function onlyMissed(page: Page): Promise<string[]> {
  await thought(page);
  await pickModel(page, "Second Wide");
  await say(page, "Other\nunknown");
  await untilIdle(page, "I am a second fake agent");
  await pickModel(page, "Fake Small");

  const told = await context(page);

  return [
    ...(await is("the first gets no old one", () => told.includes(THOUGHT), false)),
    ...(await is("but what it missed", () => told.includes("Second fake agent:"), true)),
    ...(await is("the picked model", () => controlOf(page), "Options: Fake Small")),
  ];
}

async function busy(page: Page): Promise<string[]> {
  await say(page, "permissions");
  await panelOf(page).waitFor();

  const picker = await openOptions(page);
  const other = picker.getByRole("option", { name: "Second Wide" });

  await showAgent(picker, "Second fake agent");

  const faults = [
    ...(await is("it says why", () => picker.getByText(BUSY).count(), 1)),
    ...(await is("it is off", () => other.getAttribute("aria-disabled"), "true")),
  ];

  await other.click({ force: true });
  await page.keyboard.press("ControlOrMeta+1");
  await settle(page);
  await page.keyboard.press("Escape");

  return [
    ...faults,
    ...(await is("the agent stays", () => controlOf(page), "Options: Fake Large Medium")),
  ];
}

async function held(page: Page): Promise<string[]> {
  await say(page, "permissions");
  await panelOf(page).waitFor();
  await messageOf(page).fill("think");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await page.getByText("1 waiting, held").waitFor();
  await pickModel(page, "Second Wide");

  const faults = await is("still held", () => page.getByText("1 waiting, held").count(), 1);

  await page.getByRole("button", { name: "Send next" }).click();
  await untilIdle(page, THOUGHT);

  return [
    ...faults,
    ...(await is("the second answers", () => controlOf(page), "Options: Second Wide Normal")),
  ];
}

async function pictures(page: Page): Promise<string[]> {
  await thought(page);
  await paste(page, [picture("one.png")]);
  await untilTiles(page, 1);
  await messageOf(page).fill("Look");
  await pickModel(page, "Second Wide");
  await page.getByText(REFUSED).waitFor();

  const send = page.getByRole("button", { name: "Send", exact: true });
  const faults = await is("Send", () => send.isEnabled(), false);

  await page.getByRole("button", { name: "Remove image 1" }).click();
  await untilTiles(page, 0);

  return [
    ...faults,
    ...(await is("Send without it", () => send.isEnabled(), true)),
    ...(await is("no reason any more", () => page.getByText(REFUSED).count(), 0)),
  ];
}

async function lookUp(page: Page): Promise<string[]> {
  await thought(page);
  await newThread(page);
  await say(page, "Other\nunknown");
  await untilIdle(page, "I am a fake agent");
  await openThread(page, "Think");
  await pickModel(page, "Second Wide");
  await say(page, "find cache");

  await page
    .getByRole("button", { name: /Search/ })
    .last()
    .waitFor();

  await untilIdle(page, "find cache");

  const row = page.locator("[data-entry]").getByRole("button", { name: /cache/ }).last();

  await row.click();

  return is("what it found", shows(page, /The list and the cache of its rows/), true);
}

async function kept(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const start = { ...SECOND, room, look: WIDE };

    const first = await withPage(browser, start, async (page) => {
      await thought(page);
      await pickModel(page, "Fake Small");
      await pickModel(page, "Second Wide");
      await say(page, "unknown");
      await untilIdle(page, "I am a second fake agent");

      const picker = await openOptions(page);

      await picker.getByRole("option", { name: "Deep" }).click();

      return is("the effort", () => controlOf(page), "Options: Second Wide Deep");
    });

    const second = await withPage(browser, { ...start, folder: null }, async (page) => {
      const faults = await is("the second", () => controlOf(page), "Options: Second Wide Deep");

      await pickModel(page, "Fake Small");

      return [...faults, ...(await is("the first", () => controlOf(page), "Options: Fake Small"))];
    });

    return [...first, ...second];
  });
}

async function lost(browser: Browser): Promise<string[]> {
  return inRoom(async (room) => {
    const first = await withPage(browser, { room, look: WIDE }, async (page) => {
      await thought(page);
      await say(page, "gone");
      await untilIdle(page, "I deleted this conversation.");

      return [];
    });

    const second = await withPage(browser, { room, folder: null, look: WIDE }, async (page) => {
      const told = await context(page);

      return [
        ...(await is("the new session knows", () => told.includes(THOUGHT), true)),
        ...(await is(
          "the note",
          shows(page, /^Sent 5 earlier entries of .* to Fake agent\.$/),
          true,
        )),
      ];
    });

    return [...first, ...second];
  });
}

async function cleared(page: Page): Promise<string[]> {
  const words = "The conversation was cleared here. No agent sees the messages above.";

  await thought(page);
  await messageOf(page).fill("/clear");
  await page.getByRole("button", { name: "Send", exact: true }).click();
  await page.getByText(words).waitFor();
  await pickModel(page, "Second Wide");
  await say(page, "context");
  await untilIdle(page, "I got no context.");

  return is("what was said is still shown", shows(page, words), true);
}

const CASES: Case[] = [
  { name: "the conversation", ...START, play: all },
  { name: "only what was missed", ...START, play: onlyMissed },
  { name: "while the agent works", ...START, play: busy },
  { name: "what waits", ...START, play: held },
  { name: "pictures", ...START, play: pictures },
  { name: "a look-up", ...START, play: lookUp },
  { name: "clear", ...START, play: cleared },
];

export async function check(browser: Browser): Promise<string[]> {
  const played = await playAll(browser, CASES);
  const [options, session] = await Promise.all([kept(browser), lost(browser)]);

  return [
    ...played,
    ...options.map((fault) => `options over a restart: ${fault}`),
    ...session.map((fault) => `a lost session: ${fault}`),
  ];
}
