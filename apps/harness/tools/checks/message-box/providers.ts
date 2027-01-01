import type { Browser, Locator } from "../../../web/node_modules/@playwright/test";
import type { Change, Options } from "../../../web/src/link/types";
import { box, ONE, OTHERS, OWN } from "../../../web/test/fixtures/message-box";
import { focusedIn, settle } from "../support/acting";
import { playStubs, type Stage, type StubCase } from "../support/stubbed";

const CONTROL = /^Options: /;
const CONTROL_NOW = "Options: Large Medium";
const BLOCKED = "Can be picked when Fake agent has finished.";
const CHANGES = [box({ canSend: true }), told()];

function told(more: Partial<Options> = {}): Change {
  return { kind: "options", options: { ...ONE, others: OTHERS, ...more } };
}

function rowsOf({ page }: Stage, name: string): Locator {
  return page.getByRole("listbox", { name }).getByRole("option");
}

function modelsOf(stage: Stage): () => Promise<string[]> {
  return async () => {
    const texts = await rowsOf(stage, "Model").allInnerTexts();

    return texts.map((text) => text.split("\n")[0] ?? "");
  };
}

async function open(stage: Stage): Promise<void> {
  await stage.button(CONTROL).click();
  await stage.is("the focus", () => focusedIn(stage.page), "Search models");
}

async function showOther(stage: Stage): Promise<void> {
  await rowsOf(stage, "Provider").filter({ hasText: "Other agent" }).click();
  await stage.is("the other models", modelsOf(stage), ["Second", "Third"]);
}

async function clicked(stage: Stage): Promise<void> {
  const { page, acts, button, is, stays } = stage;

  await open(stage);
  await showOther(stage);
  await stays("a click on a provider tells nothing", acts, []);
  await is("the control is as before", () => button(CONTROL_NOW).count(), 1);
  await page.keyboard.press("Escape");
  await stays("closing tells nothing", acts, []);
  await open(stage);
  await is("it opens at the own provider", modelsOf(stage), ["Large", "Small", "Tiny"]);
  await showOther(stage);
  await rowsOf(stage, "Model").filter({ hasText: "Third" }).click();
  await is("a model switches", acts, [{ kind: "pickAgent", agent: "other", model: "third" }]);
}

async function searched(stage: Stage): Promise<void> {
  const { page, acts, is } = stage;

  await open(stage);
  await showOther(stage);
  await page.getByLabel("Search models").focus();
  await page.keyboard.type("small");
  await is("nothing of the own provider", () => page.getByText("No models found").count(), 1);
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("thi");
  await is("found", modelsOf(stage), ["Third"]);
  await page.keyboard.press("ControlOrMeta+1");
  await is("told", acts, [{ kind: "pickAgent", agent: "other", model: "third" }]);
}

async function blocked(stage: Stage): Promise<void> {
  const { page, tell, acts, stays } = stage;

  tell(told({ blocked: BLOCKED }));
  await open(stage);
  await showOther(stage);
  await stage.is("why not", () => page.getByText(BLOCKED).count(), 1);
  await rowsOf(stage, "Model").filter({ hasText: "Third" }).click({ force: true });
  await page.keyboard.press("ControlOrMeta+1");
  await page.keyboard.press("Enter");
  await stays("nothing is told during a turn", acts, []);
  await rowsOf(stage, "Provider").filter({ hasText: "Fake agent" }).click();
  await settle(page);
  await page.keyboard.press("ControlOrMeta+2");

  await stage.is("the own models can be picked", acts, [
    { kind: "setOption", option: "model", worth: { kind: "choice", value: "small" } },
  ]);
}

async function later(stage: Stage): Promise<void> {
  const { page, tell, is } = stage;

  const own = OWN.map((option) => {
    return option.id === "mode" ? { ...option, running: "Plan" } : option;
  });

  const hint = page.getByText("Ask from the next turn", { exact: true });

  await is("no hint", () => hint.count(), 0);
  tell(told({ own }));
  await is("the hint beside the control", () => hint.count(), 1);
  await open(stage);

  const mode = page.getByText("From the next turn", { exact: true });

  await is("the hint at the mode", () => mode.count(), 1);
  await page.getByRole("button", { name: "Permission mode: Ask" }).hover();
  await is("what runs now", () => page.getByText("This turn still runs in Plan").count(), 1);
  tell(told());
  await is("it goes", async () => (await hint.count()) + (await mode.count()), 0);
}

const CASES: StubCase[] = [
  { name: "click", play: clicked },
  { name: "search", play: searched },
  { name: "blocked", play: blocked },
  { name: "later", play: later },
].map((one) => ({ ...one, changes: CHANGES }));

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
