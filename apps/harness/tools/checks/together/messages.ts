import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle } from "../support/acting";
import { choose, differs, goTo, rowNamed } from "../support/together/acting";
import {
  answered,
  dialogOf,
  overRestart,
  PLAN,
  press,
  SETTLE,
  tellAll,
  untilHeld,
  untilResting,
  untilRows,
} from "../support/together/real";
import { inRoom, openThread, threadRow, withPage } from "../support/threads";

const LOGIN = "Fix the login page";
const REPORT = "Done, 3 files";
const FROM = "From “Exporter”";
const SENDER = "Open the thread “Exporter”";

function queueOf(page: Page) {
  return page.getByRole("list", { name: /waiting/i });
}

async function wakes(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-answering`);

  const heading = page.getByRole("button", { name: SENDER });

  await heading.waitFor();
  await untilResting(page);

  const places = await page.getByText(REPORT, { exact: true }).evaluate((text) => {
    const box = text.getBoundingClientRect();
    const view = document.querySelector('[data-testid="conversation"]')?.getBoundingClientRect();

    return box.left - (view?.left ?? 0) < 60;
  });

  await choose(page, "Exporter", "Rename…");
  await dialogOf(page).getByRole("textbox", { name: "Name" }).fill("Export of tables");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Open the thread “Export of tables”" }).click();
  await page.getByRole("button", { name: "Actions for “Export of tables”" }).waitFor();
  await page.getByRole("button", { name: `Open the thread “${PLAN}”` }).waitFor();
  await openThread(page, PLAN);
  await goTo(page, "Export of tables");
  await page.keyboard.press("Delete");
  await rowNamed(page, "Export of tables").waitFor({ state: "detached" });
  await settle(page);

  const titles = await page.getByText("Exporter", { exact: true }).count();
  const links = await page.getByRole("button", { name: /^Open the thread/ }).count();

  return [
    ...differs("the message stands at the left", places, true),
    ...differs("a heading of a removed thread opens", links, 0),
    ...differs("its first title is left", titles, 1),
  ];
}

function firstShown(page: Page): Promise<string> {
  return page.getByTestId("conversation").evaluate((view) => {
    const start = view.getBoundingClientRect().top;

    const entries = [...view.querySelectorAll<HTMLElement>("[data-entry]")]
      .map((entry) => ({ entry, box: entry.getBoundingClientRect() }))
      .filter(({ box }) => box.bottom > start + 1)
      .sort((one, other) => one.box.top - other.box.top);

    const [first] = entries;

    return `${first?.entry.dataset.entry} at ${Math.round((first?.box.top ?? 0) - start)}`;
  });
}

async function doesNotScroll(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nlong`);
  await untilResting(page);
  await say(page, "start-soon");
  await page.getByText("I go on when it reports back.").waitFor();
  await page.getByRole("button", { name: "Stop", exact: true }).waitFor({ state: "hidden" });

  const box = await page.getByTestId("conversation").boundingBox();

  await page.mouse.move((box?.x ?? 0) + 200, (box?.y ?? 0) + 200);
  await page.mouse.wheel(0, -900);
  await settle(page);

  const before = await firstShown(page);
  const isEarly = (await threadRow(page, "Exporter, Fake agent, Working").count()) === 1;

  await threadRow(page, "Exporter, Fake agent, Finished").waitFor();
  await untilResting(page);

  const after = await firstShown(page);

  await page.keyboard.press("ControlOrMeta+End");
  await page.mouse.wheel(0, 90_000);
  await page.getByRole("button", { name: SENDER }).waitFor();

  return [
    ...differs("the report is still to come", isEarly, true),
    ...differs("the place after the report", after, before),
  ];
}

async function halts(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-late`);
  await threadRow(page, "Exporter, Fake agent, Permission").waitFor();
  await untilResting(page);
  await say(page, "steps slow");
  await page.getByRole("button", { name: "Stop", exact: true }).click();
  await untilResting(page);
  await openThread(page, "Exporter");
  await settle(page);
  await page.getByRole("button", { name: "Yes", exact: true }).click();
  await threadRow(page, `${PLAN}, Fake agent, Message`).waitFor();
  await openThread(page, PLAN);
  await page.getByText(FROM).waitFor();

  const edits = await page.getByRole("button", { name: /^Edit waiting message/ }).count();
  const rows = await rowNamed(page, PLAN).getAttribute("aria-label");

  return [
    ...differs("a message of an agent can be edited", edits, 0),
    ...differs("the mark while it is open", rows, `${PLAN}, Fake agent, Message`),
  ];
}

async function stillHeld(page: Page): Promise<string[]> {
  await threadRow(page, `${PLAN}, Fake agent, Message`).waitFor();
  await openThread(page, PLAN);
  await page.getByText(FROM).waitFor();
  await say(page, "Go on\nunknown");
  await page.getByRole("button", { name: SENDER }).waitFor();
  await page.getByText(FROM).waitFor({ state: "hidden" });
  await untilResting(page);

  return differs(
    "the message was given once",
    await page.getByRole("button", { name: SENDER }).count(),
    1,
  );
}

async function childSettled(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-late`);
  await threadRow(page, "Exporter, Fake agent, Permission").waitFor();
  await untilResting(page);
  await goTo(page, "Exporter");
  await page.keyboard.press(SETTLE);
  await settle(page);

  const isThere = await rowNamed(page, "Exporter").count();

  await openThread(page, "Exporter");
  await settle(page);
  await page.getByRole("button", { name: "Yes", exact: true }).click();
  await threadRow(page, `${PLAN}, Fake agent, Finished`).waitFor();
  await openThread(page, PLAN);
  await page.getByRole("button", { name: SENDER }).waitFor();
  await untilResting(page);
  await goTo(page, PLAN);
  await page.keyboard.press(SETTLE);
  await press(page, "Settle both");
  await untilHeld(page, 2);

  return differs("a waiting child is settled", isThere, 1);
}

async function parentSettled(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-late`);
  await threadRow(page, "Exporter, Fake agent, Permission").waitFor();
  await untilResting(page);
  await openThread(page, "Exporter");
  await choose(page, PLAN, "Settle");
  await untilHeld(page, 1);

  const alone = await untilRows(page, "1 harness-demo | 2 Exporter", "the child alone");

  await page.getByRole("button", { name: "Yes", exact: true }).click();
  await page.getByRole("button", { name: "Settled, no threads" }).waitFor();

  return [
    ...alone,
    ...(await untilRows(page, `1 harness-demo | 2 ${PLAN} | 3 Exporter`, "it comes back above")),
  ];
}

async function childRemoved(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-late`);
  await threadRow(page, "Exporter, Fake agent, Permission").waitFor();
  await untilResting(page);
  await goTo(page, "Exporter");
  await page.keyboard.press("Delete");
  await press(page, "Remove");
  await page.getByRole("button", { name: "Started “Exporter”, done" }).click();
  await settle(page);

  const open = await page.getByRole("button", { name: `Actions for “${PLAN}”` }).count();

  await answered(page, LOGIN);

  return [
    ...differs("the open thread", open, 1),
    ...(await untilRows(page, `1 harness-demo | 2 ${PLAN}`)),
  ];
}

async function childFails(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\nstart-failing`);
  await threadRow(page, "Exporter, Fake agent, Failed").waitFor();
  await untilResting(page);

  const told = await page.getByRole("button", { name: SENDER }).count();

  await openThread(page, "Exporter");
  await page.getByRole("button", { name: "Retry", exact: true }).waitFor();

  return differs("a report of a failed thread", told, 0);
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  const alone = (play: (page: Page) => Promise<string[]>) => (used: Browser) => {
    return inRoom((room) => withPage(used, { room }, play));
  };

  return tellAll(browser, [
    { name: "a report wakes", play: alone(wakes) },
    { name: "a report does not scroll", play: alone(doesNotScroll) },
    {
      name: "a held thread",
      play: (used) => overRestart(used, { before: halts, after: stillHeld }),
    },
    { name: "the child waits for the user", play: alone(childSettled) },
    { name: "the parent is settled", play: alone(parentSettled) },
    { name: "the child is removed", play: alone(childRemoved) },
    { name: "the child fails", play: alone(childFails) },
  ]);
}
