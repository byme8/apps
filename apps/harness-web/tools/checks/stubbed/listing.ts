import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  choose,
  differs,
  goTo,
  type Played,
  playStubbed,
  onRow,
  rowNamed,
  rowsIn,
  stateOf,
  turn,
  twoGroups,
} from "../support/together/acting";
import type { Core } from "../support/together/core";

const STILL_ACTIVE = "Can be settled when its agent has finished.";
const TIP_MS = 900;

async function folds(page: Page, core: Core): Promise<string[]> {
  await page.getByRole("button", { name: "Fold Plan" }).click();

  const folded = await rowsIn(page);
  const name = await rowNamed(page, "Plan").getAttribute("aria-label");

  await page.getByRole("button", { name: "Unfold Plan" }).click();
  await rowNamed(page, "Release").click();

  const closed = await rowsIn(page);

  return [
    ...differs("folded", folded.startsWith("1 Release | 2 Plan | 1 Checkout"), true),
    ...differs("the name", name, "Plan, Fake agent, folded, 2 below"),
    ...differs("closed", closed.startsWith("1 Release | 1 Checkout"), true),
    ...differs("opened", core.heard("open"), []),
  ];
}

async function byKeys(page: Page, core: Core): Promise<string[]> {
  const faults: string[] = [];

  const press = async (key: string, wanted: string): Promise<void> => {
    await page.keyboard.press(key);
    await turn(page);
    faults.push(...(await onRow(page, wanted)).map((fault) => `after ${key}, ${fault}`));
  };

  await goTo(page, "Plan");
  await press("ArrowRight", "Notes");
  await press("ArrowRight", "Prices");
  await press("ArrowRight", "Prices");
  await press("ArrowLeft", "Notes");
  await press("ArrowLeft", "Notes");
  await press("ArrowDown", "Checkout");
  await press("ArrowUp", "Notes");
  await press("ArrowLeft", "Plan");
  await press("ArrowLeft", "Plan");
  await press("ArrowDown", "Checkout");
  await press("F2", "Checkout");
  await press("End", "Fonts");

  return [
    ...faults,
    ...differs("renamed", core.heard("renameGroup"), [{ kind: "renameGroup", group: 2 }]),
  ];
}

async function settles(page: Page): Promise<string[]> {
  await goTo(page, "Basket");
  await page.keyboard.press("ControlOrMeta+Shift+s");

  const rows = await rowsIn(page);
  const isNext = await onRow(page, "Checkout");

  await page.getByRole("button", { name: "Settled, 1 thread" }).click();
  await turn(page);

  const settled = await rowsIn(page);
  const isOn = await onRow(page, "Basket");

  await page.keyboard.press("Escape");
  await turn(page);

  const isBack = await onRow(page, "Checkout");

  return [
    ...differs("still listed", rows.includes("Basket"), false),
    ...isNext,
    ...differs("the settled", settled, "1 Basket"),
    ...isOn,
    ...isBack.map((fault) => `back in the threads, ${fault}`),
  ];
}

async function bringsBack(page: Page): Promise<string[]> {
  await page.getByRole("button", { name: "Settled, 1 thread" }).click();
  await rowNamed(page, "Basket").hover();
  await page.getByRole("button", { name: "Bring back Basket" }).click();
  await page.getByText("Nothing is settled.").waitFor();
  await page.getByRole("button", { name: "Back to the threads" }).click();

  return differs("the rows", (await rowsIn(page)).includes("1 Checkout | 2 Basket"), true);
}

async function asks(page: Page, core: Core): Promise<string[]> {
  await rowNamed(page, "Plan").hover();
  await page.getByRole("button", { name: "Settle Plan" }).click();
  await page.getByRole("alertdialog").waitFor();
  await turn(page);

  const isOn = await onRow(page, "Cancel");

  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await turn(page);

  const rows = await rowsIn(page);

  return [
    ...isOn,
    ...differs("chosen", core.heard("decide").length, 1),
    ...differs("the rows", rows.startsWith("1 Release | 2 Notes | 3 Prices | 1 Checkout"), true),
  ];
}

async function isActive(page: Page, core: Core): Promise<string[]> {
  await rowNamed(page, "Basket").hover();
  await page.waitForTimeout(TIP_MS);

  const button = page.getByRole("button", { name: "Settle Basket" });

  await button.hover();
  await page.waitForTimeout(TIP_MS);

  const tips = await page.getByText(STILL_ACTIVE).count();

  await button.click({ force: true });
  await goTo(page, "Basket");
  await page.keyboard.press("ControlOrMeta+Shift+s");
  await choose(page, "Basket", "Settle");

  const isOpen = (await page.getByRole("menu").count()) === 1;
  const item = page.getByRole("menuitem", { name: "Settle", exact: true });
  const why = await item.getAttribute("aria-description");

  await item.hover({ force: true });
  await page.waitForTimeout(TIP_MS);

  return [
    ...differs("tips on the row", tips, 1),
    ...differs("settled", core.heard("settle"), []),
    ...differs("the menu stays", isOpen, true),
    ...differs("why", why, STILL_ACTIVE),
    ...differs("tips on the menu", await page.getByText(STILL_ACTIVE).count(), 1),
  ];
}

const SETTLED = (): Played["state"] => {
  const state = twoGroups();

  state.threads = state.threads.map((one) => (one.id === 4 ? { ...one, isSettled: true } : one));

  return state;
};

const WORKING = (): Played["state"] => {
  const state = twoGroups();

  state.threads = state.threads.map((one) => (one.id === 4 ? { ...one, mark: "working" } : one));

  return state;
};

async function empty(page: Page): Promise<string[]> {
  await page.getByText("All threads are settled.").waitFor();
  await page.getByRole("button", { name: "Settled, 1 thread" }).click();
  await turn(page);

  return onRow(page, "Only");
}

const CASES: Played[] = [
  { name: "folding", state: twoGroups(), play: folds },
  { name: "the keys of the list", state: twoGroups(), play: byKeys },
  { name: "settling by keys", state: twoGroups(), play: settles },
  { name: "bringing back", state: SETTLED(), play: bringsBack },
  { name: "settling a tree", state: twoGroups(), play: asks },
  { name: "an active thread", state: WORKING(), play: isActive },
  {
    name: "every thread settled",
    state: stateOf([{ id: 1, title: "Only", isSettled: true }], { folders: [] }),
    play: empty,
  },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
