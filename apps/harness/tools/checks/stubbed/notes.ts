import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import {
  choose,
  differs,
  focusedName,
  type Played,
  playStubbed,
  SMALLEST,
  turn,
  twoGroups,
} from "../support/together/acting";
import type { Core } from "../support/together/core";
import { answerNotes, byAgent, type Desk, goes, openNotes } from "../support/together/notes";

const FIRST = "On Friday.";
const THEIRS = "On **Monday**.";
const SENT_MS = 400;

type Play = (page: Page, core: Core, desk: Desk) => Promise<string[]>;

const fieldOf = (page: Page) => page.getByRole("textbox", { name: "Notes" });

async function openByKeys(page: Page): Promise<void> {
  await choose(page, "Release", "Notes…");
  await fieldOf(page).waitFor();
  await turn(page);
}

async function onList(page: Page): Promise<string[]> {
  const [on] = (await focusedName(page)).split(",");

  return differs("the focus", on, "Release");
}

const saves: Play = async (page, _core, desk) => {
  await openByKeys(page);

  const isOn = differs("the focus", await focusedName(page), "Notes");
  const isDisabled = await page.getByRole("button", { name: "Save" }).isDisabled();

  await page.keyboard.type(" No tests.");
  await page.keyboard.press("ControlOrMeta+Enter");
  await turn(page);

  return [
    ...isOn,
    ...differs("Save before a letter", isDisabled, true),
    ...differs("the notes", desk.saved, `${FIRST} No tests.`),
    ...differs("the dialog", await page.getByRole("alertdialog").count(), 0),
    ...(await onList(page)),
  ];
};

const leaves: Play = async (page, _core, desk) => {
  await openByKeys(page);
  await page.keyboard.type("!");
  await page.keyboard.press("Escape");
  await page.getByText("Your changes are not saved.").waitFor();
  await turn(page);

  const isAsked = differs("the focus", await focusedName(page), "Keep editing");

  await page.keyboard.press("Escape");
  await turn(page);

  const isKept = differs("after Escape", await focusedName(page), "Notes");
  const text = await fieldOf(page).inputValue();

  await page.keyboard.press("Escape");
  await turn(page);
  await page.getByRole("button", { name: "Discard" }).click();
  await turn(page);

  return [
    ...isAsked,
    ...isKept,
    ...differs("the text", text, `${FIRST}!`),
    ...differs("the notes", desk.saved, FIRST),
    ...differs("the dialog", await page.getByRole("alertdialog").count(), 0),
    ...(await onList(page)),
  ];
};

const followsAgent: Play = async (page, core, desk) => {
  await openByKeys(page);
  core.tell(...byAgent(core.state, desk, THEIRS));
  await turn(page);

  const text = await fieldOf(page).inputValue();

  await page.keyboard.press("Escape");
  await turn(page);

  return [
    ...differs("the text", text, THEIRS),
    ...differs("the dialog", await page.getByRole("alertdialog").count(), 0),
  ];
};

async function bothShown(page: Page, core: Core, desk: Desk): Promise<string[]> {
  await openByKeys(page);
  await page.keyboard.type(" Mine.");
  await page.waitForTimeout(SENT_MS);
  core.tell(...byAgent(core.state, desk, THEIRS));
  await page.getByText("“Plan” changed these notes").waitFor();

  const bold = await page.getByLabel("Their notes").locator("strong").textContent();
  const save = await page.getByRole("button", { name: "Save" }).isDisabled();

  return [
    ...differs("their text", bold, "Monday"),
    ...differs("Save while both are there", save, true),
    ...differs("my text", await fieldOf(page).inputValue(), `${FIRST} Mine.`),
  ];
}

const usesTheirs: Play = async (page, core, desk) => {
  const faults = await bothShown(page, core, desk);

  await page.getByRole("button", { name: "Use theirs" }).click();
  await turn(page);

  return [
    ...faults,
    ...differs("the text", await fieldOf(page).inputValue(), THEIRS),
    ...differs("the focus", await focusedName(page), "Notes"),
  ];
};

const keepsMine: Play = async (page, core, desk) => {
  const faults = await bothShown(page, core, desk);

  await page.keyboard.type(" More.");
  await page.getByRole("button", { name: "Keep mine" }).click();
  await turn(page);
  await page.getByRole("button", { name: "Save" }).click();
  await turn(page);

  return [...faults, ...differs("the notes", desk.saved, `${FIRST} Mine. More.`)];
};

const underWay: Play = async (page, core, desk) => {
  await openByKeys(page);
  await page.keyboard.type(" Mine.");
  core.tell(...byAgent(core.state, desk, THEIRS));
  await page.waitForTimeout(SENT_MS);

  return differs("my text", await fieldOf(page).inputValue(), `${FIRST} Mine.`);
};

const isGone: Play = async (page, core, desk) => {
  await openByKeys(page);
  await page.keyboard.type(" Mine.");
  await page.waitForTimeout(SENT_MS);
  core.tell(...goes(core.state, desk));
  await page.getByText("This group is not there any more.").waitFor();

  return [
    ...differs("Save", await page.getByRole("button", { name: "Save" }).isDisabled(), true),
    ...differs("my text", await fieldOf(page).inputValue(), `${FIRST} Mine.`),
  ];
};

const small: Play = async (page, core, desk) => {
  await page.getByRole("button", { name: "Threads", exact: true }).click();
  await openByKeys(page);
  await page.keyboard.type(" Mine.");
  await page.waitForTimeout(SENT_MS);
  core.tell(...byAgent(core.state, desk, THEIRS));
  await turn(page);

  const faults: string[] = [];

  for (const name of ["Use theirs", "Keep mine", "Cancel", "Save"]) {
    const box = await page.getByRole("button", { name }).boundingBox();
    const isInside = box !== null && box.y >= 0 && box.y + box.height <= SMALLEST.height;

    faults.push(...(isInside ? [] : [`"${name}" is out of the window`]));
  }

  return faults;
};

function noted(name: string, play: Play, look = {}): Played {
  const desk: Desk = { saved: "", dialog: null };

  return {
    name,
    state: twoGroups(),
    look,
    answers: {
      openNotes: (state) => openNotes(state, desk, FIRST),
      notes: (state, intent) => answerNotes(state, desk, intent),
    },
    play: (page, core) => play(page, core, desk),
  };
}

const CASES: Played[] = [
  noted("saving", saves),
  noted("leaving", leaves),
  noted("an agent changes notes nobody edits", followsAgent),
  noted("their version is used", usesTheirs),
  noted("my version is kept", keepsMine),
  noted("letters under way", underWay),
  noted("the group goes", isGone),
  noted("the smallest window", small, SMALLEST),
];

export function check(browser: Browser): Promise<string[]> {
  return playStubbed(browser, CASES);
}
