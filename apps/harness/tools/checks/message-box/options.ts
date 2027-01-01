import type { Browser, Locator } from "../../../web/node_modules/@playwright/test";
import type { Change, Options } from "../../../web/src/link/types";
import { shown } from "../../../web/test/fixtures";
import { box, ONE, OTHERS } from "../../../web/test/fixtures/message-box";
import { focusedIn, settle } from "../support/acting";
import { hasFocus, playStubs, type Stage, type StubCase } from "../support/stubbed";

const CONTROL = /^Options: /;
const READY = box({ canSend: true });
const BLOCKED = "Can be picked when Fake agent has finished.";

function options(more: Partial<Options> = {}): Change {
  return { kind: "options", options: { ...ONE, ...more } };
}

function pickerOf({ page }: Stage): Locator {
  return page.getByRole("dialog", { name: "Options" });
}

function isOpen(stage: Stage): () => Promise<boolean> {
  return async () => (await pickerOf(stage).count()) === 1;
}

function set(option: string, value: string) {
  return { kind: "setOption", option, worth: { kind: "choice", value } } as const;
}

async function open(stage: Stage): Promise<void> {
  await stage.button(CONTROL).click();
  await stage.is("the picker", isOpen(stage), true);
  await stage.is("the focus", () => focusedIn(stage.page), "Search models");
}

function valuesOf({ page }: Stage, name: string): () => Promise<string[]> {
  return async () => {
    const texts = await page.getByRole("listbox", { name }).getByRole("option").allInnerTexts();

    return texts.map((text) => text.split("\n")[0] ?? "");
  };
}

async function clicked(stage: Stage): Promise<void> {
  const { page, button, acts, is } = stage;

  await is("the control", () => button("Options: Large Medium").count(), 1);
  await button(CONTROL).hover();
  await is("the tooltip", () => page.getByText("Permission mode: Ask").count(), 1);
  await open(stage);
  await page.getByRole("option", { name: "Small" }).click();
  await is("the focus on the levels", () => focusedIn(page), "Effort");
  await page.getByRole("option", { name: "High" }).click();
  await is("told", acts, [set("model", "small"), set("effort", "high")]);
  await is("the picker stays", isOpen(stage), true);
}

async function searched(stage: Stage): Promise<void> {
  const { page, heard, acts, is } = stage;

  await open(stage);
  await page.keyboard.type("nothing like it");
  await is("none", () => page.getByText("No models found").count(), 1);
  await page.keyboard.press("Enter");
  await is("told nothing", acts, []);
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("old TI");
  await is("the names of a group count", valuesOf(stage, "Model"), ["Tiny"]);
  await page.keyboard.press("Enter");
  await is("told", acts, [set("model", "tiny")]);
  await is("nothing is sent", () => heard().filter(({ kind }) => kind === "send").length, 0);
}

async function byKeys(stage: Stage): Promise<void> {
  const { page, acts, is } = stage;

  await open(stage);
  await page.keyboard.press("ControlOrMeta+3");
  await is("by number", acts, [set("model", "tiny")]);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await is("by arrow in the levels", () => acts().at(-1), set("effort", "high"));
  await page.keyboard.press("Shift+Tab");
  await is("back to the models", () => focusedIn(page), "Model");
  await page.keyboard.press("Shift+Tab");
  await is("back to the search", () => focusedIn(page), "Search models");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");
  await is("by arrow in the models", () => acts().at(-1), set("model", "small"));
}

async function round(stage: Stage): Promise<void> {
  const { page, is } = stage;
  const passed: string[] = [];

  await open(stage);

  for (let step = 0; step < 9; step += 1) {
    passed.push(await focusedIn(page));
    await page.keyboard.press("Tab");
    await page.waitForTimeout(100);
  }

  const first = ["Search models", "Model", "Effort", "Standard"];
  const isRound = passed.indexOf("Search models", 1) > 0;

  await is("the order", () => passed.slice(0, first.length), first);
  await is(`round again: ${passed.join(", ")}`, () => isRound, true);
}

async function foot(stage: Stage): Promise<void> {
  const { page, button, field, acts, is } = stage;
  const items = page.getByRole("menuitemradio");

  await open(stage);
  await page.getByRole("radio", { name: "Fast" }).click();
  await button("Permission mode: Ask").click();
  await is("the modes", () => items.count(), 3);
  await is("the focus in the modes", () => focusedIn(page), "Permission mode");
  await is("a group", () => page.getByText("Without asking").count(), 1);
  await page.keyboard.press("Escape");
  await is("Escape closes the list", () => items.count(), 0);
  await is("the picker stays", isOpen(stage), true);
  await button("Permission mode: Ask").click();
  await items.filter({ hasText: "Allow all" }).click();

  await is("told", acts, [
    { kind: "setOption", option: "fast", worth: { kind: "switch", isOn: true } },
    set("mode", "all"),
  ]);

  await is("the list is gone", () => items.count(), 0);
  await page.keyboard.press("Escape");
  await is("Escape closes the picker", isOpen(stage), false);
  await is("the focus", hasFocus(field), true);
}

async function disconnected(stage: Stage): Promise<void> {
  const { page, button, tell, is } = stage;

  await open(stage);
  tell(options({ own: [] }));
  await settle(page);
  await is("it stays open", isOpen(stage), true);
  await is("the models stay", valuesOf(stage, "Model"), ["Large", "Small", "Tiny"]);
  await page.keyboard.press("Escape");
  await is("closed", isOpen(stage), false);
  await is("it cannot be opened", () => button(CONTROL).isEnabled(), false);
}

async function closed(stage: Stage): Promise<void> {
  const { page, button, field, heard, is } = stage;

  await open(stage);
  await page.keyboard.press("Escape");
  await is("by Escape", isOpen(stage), false);
  await is("the focus after it", hasFocus(field), true);
  await open(stage);
  await settle(page);

  const { x = 0, y = 0, width = 0 } = (await button(CONTROL).boundingBox()) ?? {};

  await page.mouse.click(x + width / 2, y + 10);
  await is("by a second click", isOpen(stage), false);
  await is("the focus after the second click", hasFocus(field), true);
  await open(stage);
  await settle(page);

  const stop = await page.getByText("Thread finished").boundingBox();

  await page.mouse.click((stop?.x ?? 0) + 5, (stop?.y ?? 0) + 5);
  await is("by a click outside", isOpen(stage), false);
  await is("the click does nothing else", () => heard().some(({ kind }) => kind === "open"), false);
  await is("the focus after the click outside", hasFocus(field), true);
  await page.keyboard.type("/");
  await is("the commands open after it", () => page.getByRole("option").count(), 1);
}

async function switched(stage: Stage): Promise<void> {
  const { page, tell, is } = stage;

  await open(stage);
  tell(...shown({ thread: 2 }), READY, options());
  await is("it closes with its thread", isOpen(stage), false);
  await page.keyboard.press("ControlOrMeta+2");
  await is("told nothing", stage.acts, []);
}

async function refused(stage: Stage): Promise<void> {
  const { page, tell, button, is } = stage;

  await open(stage);
  await page.getByRole("option", { name: "Small" }).click();
  tell(options({ model: "Small" }));
  await is("the control", () => button("Options: Small Medium").count(), 1);
  tell(options());
  await is("it goes back", () => button("Options: Large Medium").count(), 1);
  await is("the picker stays", isOpen(stage), true);
}

async function agents(stage: Stage): Promise<void> {
  const { page, tell, acts, is } = stage;

  await open(stage);
  tell(options({ others: OTHERS }));

  await is("the providers", valuesOf(stage, "Provider"), ["Fake agent", "Other agent"]);
  await is("the own models", valuesOf(stage, "Model"), ["Large", "Small", "Tiny"]);
  await page.keyboard.press("ArrowLeft");
  await is("to the providers", () => focusedIn(page), "Provider");
  await page.keyboard.press("ArrowDown");
  await is("the other models", valuesOf(stage, "Model"), ["Second", "Third"]);

  await is(
    "no levels of the first",
    () => page.getByRole("listbox", { name: "Effort" }).count(),
    0,
  );

  await is("told nothing yet", acts, []);
  await page.keyboard.press("ArrowRight");
  await is("to the models", () => focusedIn(page), "Model");
  await page.keyboard.press("ControlOrMeta+1");
  await is("told", acts, [{ kind: "pickAgent", agent: "other", model: "second" }]);
  tell(options({ others: OTHERS, blocked: BLOCKED }));
  await is("why not", () => page.getByText(BLOCKED).count(), 1);
  await page.getByRole("option", { name: "Third" }).click({ force: true });
  await page.keyboard.press("ControlOrMeta+1");
  await is("told no more", async () => (await settle(page), acts().length), 1);
}

const COMMANDS: Change = {
  kind: "commands",
  commands: [{ name: "review", description: "", hint: null }],
};

const CHANGES = [READY, options(), COMMANDS];

const CASES: StubCase[] = [
  { name: "click", play: clicked },
  { name: "search", play: searched },
  { name: "keys", play: byKeys },
  { name: "round", play: round },
  { name: "foot", play: foot },
  { name: "disconnected", play: disconnected },
  { name: "closed", play: closed },
  { name: "switch", play: switched },
  { name: "refused", play: refused },
  { name: "agents", play: agents },
].map((one) => ({ ...one, changes: CHANGES }));

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
