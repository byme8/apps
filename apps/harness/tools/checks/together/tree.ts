import { type Browser, type Page, webkit } from "../../../web/node_modules/@playwright/test";
import { say } from "../app";
import { settle } from "../support/acting";
import { choose, differs, goTo, onRow, rowNamed, rowsIn } from "../support/together/acting";
import {
  answered,
  buildTree,
  HELP,
  overRestart,
  PLAN,
  tellAll,
  TREE,
  untilResting,
  untilRows,
} from "../support/together/real";
import { inRoom, newThread, openThread, untilOpen, withPage } from "../support/threads";

const FOLDED = TREE.replace(" | 4 Columns | 4 Widths", "");
const COLUMNS = "Columns";

const HIDING = "Exporter, Fake agent, harness-demo, folded, 2 below, Permission";

async function folds(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await openThread(page, COLUMNS);
  await say(page, "permissions");
  await openThread(page, PLAN);
  await rowNamed(page, "Exporter").getByRole("button", { name: "Fold Exporter" }).click();
  faults.push(...(await untilRows(page, FOLDED, "folded")));

  const name = await rowNamed(page, "Exporter").getAttribute("aria-label");

  await page.getByRole("treeitem", { name: /^Release, / }).click();
  await settle(page);

  const release = page.getByRole("treeitem", { name: /^Release, / });
  const closed = await release.getAttribute("aria-label");

  await page.getByRole("treeitem", { name: /^Release, / }).click();

  return [
    ...faults,
    ...differs("the folded one", name, HIDING),
    ...differs("the closed group", closed, "Release, 6, Permission"),
  ];
}

async function unfolds(page: Page): Promise<string[]> {
  const faults = await untilRows(page, FOLDED, "still folded");

  await openThread(page, "Exporter");
  await say(page, "start-thread");
  await page.getByRole("button", { name: "Started “Exporter”, done" }).waitFor();
  await untilResting(page);
  faults.push(...(await untilRows(page, FOLDED, "an agent starts one below a folded one")));

  await page.getByRole("button", { name: "Started “Exporter”, done" }).click();

  const shown = TREE.replace("4 Widths", "4 Widths | 4 Exporter");

  return [...faults, ...(await untilRows(page, shown, "opening the one below"))];
}

async function byKeys(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  const steps: [string, string, string?][] = [
    ["ArrowLeft", "Exporter", FOLDED],
    ["ArrowLeft", PLAN],
    ["ArrowRight", "Exporter"],
    ["ArrowRight", "Exporter", TREE],
    ["ArrowRight", COLUMNS],
    ["ArrowLeft", "Exporter"],
  ];

  await goTo(page, "Exporter");

  for (const [key, on, rows] of steps) {
    await page.keyboard.press(key);

    if (rows) {
      faults.push(...(await untilRows(page, rows, `the rows after ${key}`)));
    }

    await settle(page);
    faults.push(...(await onRow(page, on)).map((fault) => `after ${key}, ${fault}`));
  }

  return faults;
}

async function drafts(page: Page): Promise<string[]> {
  const faults = await buildTree(page);

  await choose(page, "Exporter", "New thread under this one");
  await page.getByText("Under “Exporter”").waitFor();
  await untilOpen(page, "New thread");
  faults.push(...(await onRow(page, "Message")));
  await say(page, "Rounding\nunknown");
  await page.getByText(HELP).last().waitFor();

  const shown = TREE.replace("4 Widths", "4 Widths | 4 Rounding");

  return [...faults, ...(await untilRows(page, shown, "the thread of the draft"))];
}

async function topRow(page: Page): Promise<[string, number]> {
  return page.getByRole("tree").evaluate((tree) => {
    const start = tree.getBoundingClientRect().top;
    const rows = [...tree.querySelectorAll<HTMLElement>("[data-row]")];
    const row = rows.find((one) => one.getBoundingClientRect().bottom > start + 1);

    return [row?.ariaLabel?.split(",")[0] ?? "", (row?.getBoundingClientRect().top ?? 0) - start];
  });
}

async function keepsPlace(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ntree-wide`);
  await page.locator('[role="treeitem"][aria-setsize="40"]').first().waitFor();
  await untilResting(page);
  await newThread(page);
  await answered(page, "Fix the login page");
  await openThread(page, PLAN);
  await say(page, "start-later real");
  await page.getByRole("tree").evaluate((tree) => (tree.scrollTop = 700));
  await settle(page);

  const [before, at] = await topRow(page);

  await rowNamed(page, "Newcomer").waitFor({ state: "attached" });
  await page.getByRole("button", { name: "Settled, 1 thread" }).waitFor();
  await untilResting(page);

  const [after, now] = await topRow(page);
  const isSame = before === after && Math.abs(at - now) <= 1;

  return isSame ? [] : [`the top row is ${after} at ${now} and was ${before} at ${at}`];
}

async function filtered(page: Page): Promise<string[]> {
  const faults = await buildTree(page);
  const filter = page.getByRole("combobox", { name: "Filter by folder" });

  await filter.click();
  await page.getByRole("option", { name: /^harness-demo/ }).click();
  await page.keyboard.press("Escape");
  await settle(page);

  return [...faults, ...differs("the tree in its folder", await rowsIn(page), TREE)];
}

async function narrowList(page: Page): Promise<void> {
  const box = await page.getByRole("separator").first().boundingBox();

  if (box) {
    await page.mouse.move(box.x + box.width / 2, 300);
    await page.mouse.down();
    await page.mouse.move(120, 300, { steps: 4 });
    await page.mouse.up();
  }

  await settle(page);
}

async function widths(page: Page): Promise<string[]> {
  await say(page, `${PLAN}\ntree-deep`);
  await rowNamed(page, "Edge cases of the rounding").waitFor();
  await untilResting(page);
  await narrowList(page);
  await openThread(page, "Edge cases of the rounding");
  await say(page, "permissions");
  await openThread(page, PLAN);

  await rowNamed(page, "Edge cases of the rounding").getByText("Permission").waitFor({
    state: "attached",
  });

  const found = await rowNamed(page, "Edge cases of the rounding").evaluate((row) => {
    const word = [...row.querySelectorAll("span")].findLast(
      (one) => one.innerText === "Permission",
    );

    const slot = word?.parentElement?.getBoundingClientRect();
    const place = word?.getBoundingClientRect();

    return {
      title: row.querySelector(".truncate")?.getBoundingClientRect().width ?? 0,
      isWordHidden: slot && place ? place.top >= slot.bottom - 1 : false,
    };
  });

  return [
    ...(found.title >= 64 ? [] : [`${found.title} px of the title are left`]),
    ...differs("the word of the mark is away", found.isWordHidden, true),
  ];
}

export const engines = [webkit];

export function check(browser: Browser): Promise<string[]> {
  const alone =
    (play: (page: Page) => Promise<string[]>, width = 1300) =>
    (used: Browser) =>
      inRoom((room) => withPage(used, { room, look: { width } }, play));

  return tellAll(browser, [
    { name: "folding", play: (used) => overRestart(used, { before: folds, after: unfolds }) },
    { name: "Left and Right", play: alone(byKeys) },
    { name: "a thread under this one", play: alone(drafts) },
    { name: "the list keeps its place", play: alone(keepsPlace) },
    { name: "the filter", play: alone(filtered) },
    { name: "a narrow list", play: alone(widths) },
  ]);
}
