import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import { allow, settle } from "../support/acting";
import { allOf, checkedOnDesk } from "../support/console/desk";
import {
  ask,
  button,
  type Desk,
  openForm,
  says,
  start,
  textOf,
  use,
  YOUR_TURN,
} from "../support/console/moves";
import { same } from "../support/threads";

type Used = { kind: string; go: string; shows: string | RegExp; answer?: Answer };
type Answer = (main: Page) => Promise<void>;
type Refused = { kind: string; field: string; go: string; problem: string; text?: string };

const ALLOW = "Ask for permission";
const FILE_NAME = "Name the file with small letters, digits and dashes only.";

const pick: Answer = async (main) => {
  await main.getByRole("radio", { name: "Measure them again" }).click();
  await button(main, "Submit").click();
};

const USED: Used[] = [
  { kind: "Read", go: "Run", shows: /^Read src\/list\.ts/ },
  { kind: "Edit", go: ALLOW, shows: /^Edit src\/list\.ts/, answer: allow },
  { kind: "Create", go: ALLOW, shows: /^Write src\/measure\.ts/, answer: allow },
  { kind: "Command", go: ALLOW, shows: /^bun test/, answer: allow },
  { kind: "Search", go: "Run", shows: /^Search for “measureRows”/ },
  { kind: "Fetch", go: "Run", shows: /^Fetch https:\/\/example\.com\/docs\/lists/ },
  { kind: "Other tool", go: "Run", shows: /^Check the calendar/ },
];

const REFUSED: Refused[] = [
  { kind: "Think", field: "Thought", go: "Show thought", problem: "Write the thought first." },
  { kind: "Read", field: "File", go: "Run", problem: "Fill in “File” first." },
  { kind: "Edit", field: "File", go: ALLOW, problem: "Fill in “File” first." },
  { kind: "Create", field: "File", go: ALLOW, problem: "Fill in “File” first." },
  { kind: "Command", field: "Command", go: ALLOW, problem: "Fill in “Command” first." },
  { kind: "Search", field: "Search for", go: "Run", problem: "Fill in “Search for” first." },
  { kind: "Fetch", field: "Address", go: "Run", problem: "Fill in “Address” first." },
  { kind: "Other tool", field: "Name", go: "Run", problem: "Fill in “Name” first." },
  { kind: "Question", field: "Question", go: "Ask question", problem: "Write the question first." },
  {
    kind: "Question",
    field: "Choices, one on each line",
    go: "Ask question",
    problem: "Write at least one choice first.",
    text: " \n ",
  },
  { kind: "Page", field: "Title", go: "Show page", problem: "Fill in “Title” first." },
  { kind: "Blocked page", field: "Page", go: "Show page", problem: "Fill in “Page” first." },
  {
    kind: "Page from a file",
    field: "File",
    go: "Show page",
    problem: FILE_NAME,
    text: "../chart",
  },
  {
    kind: "Change its source",
    field: "File",
    go: "Change source",
    problem: FILE_NAME,
    text: "Chart.html",
  },
];

function rows(main: Page): Locator {
  return main.locator("[data-entry]");
}

async function tell({ console, main }: Desk, text: string): Promise<void> {
  await console.getByLabel("Reply as the agent").fill(text);
  await console.keyboard.press("Enter");
  await rows(main).getByText(text).last().waitFor();
}

async function everyTool(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk);

  await use(console, "Think", "Show thought");
  await rows(main).getByText("When the width changes, they are too old.").waitFor();

  for (const { kind, go, shows, answer } of USED) {
    await tell(desk, `Next: ${kind}`);
    await use(console, kind, go);
    await answer?.(main);
    await rows(main).getByRole("button", { name: shows }).last().waitFor();
    await says(console, YOUR_TURN);
  }

  await use(console, "Question", "Ask question");
  await says(console, "Answer in Harness, or press Take back under Running.");
  await pick(main);
  await console.getByText("Answered “Measure them again”.").first().waitFor();
  await use(console, "Plan", "Show plan");
  await main.getByText("Measure the rows again").last().waitFor();
  await button(console, "End turn").click();
  await says(console, "Turn ended.");

  return [];
}

async function everyRefusal(desk: Desk): Promise<string[]> {
  const { console, main } = desk;
  const faults: string[] = [];

  await ask(desk);
  await rows(main).first().waitFor();

  const before = await rows(main).count();

  for (const { kind, field, go, problem, text = "" } of REFUSED) {
    const form = await openForm(console, kind);
    const written = form.getByLabel(field, { exact: true }).first();

    await written.fill(text);
    await form.getByRole("button", { name: go, exact: true }).click();
    await form.getByRole("alert").waitFor();
    faults.push(...same(`${kind}, ${field}`, await form.getByRole("alert").innerText(), problem));
    faults.push(...same(`${kind}: the text`, await written.inputValue(), text));
    await console.keyboard.press("Escape");
    await form.waitFor({ state: "detached" });
  }

  const plan = await openForm(console, "Plan");

  faults.push(...same("fields of a plan", await plan.getByRole("textbox").count(), 3));

  for (let left = 3; left > 0; left -= 1) {
    await plan.getByRole("button", { name: "Remove step 1" }).click();
  }

  await button(console, "Show plan").click();
  await plan.getByText("Write at least one step first.").waitFor();
  await button(console, "Add a step").click();
  await button(console, "Show plan").click();
  await main.getByText("Show the result").last().waitFor();

  return [...faults, ...same("rows after refusals", (await rows(main).count()) - before, 1)];
}

async function finishes(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk);
  await start(console, "Search");
  await console.getByLabel("Output", { exact: true }).fill("nothing was found");
  await button(console, "Failed").click();
  await console.getByRole("heading", { name: "Running" }).waitFor({ state: "hidden" });

  const row = rows(main)
    .getByRole("button", { name: /^Search for “measureRows”/ })
    .last();

  await row.click();
  await main.getByText("nothing was found").first().waitFor();

  await tell(desk, "And a file.");

  const failed = await openForm(console, "Read");

  await failed.getByRole("button", { name: "Failed", exact: true }).click();
  await failed.getByRole("button", { name: "Run", exact: true }).click();

  await rows(main)
    .getByRole("button", { name: /^Read src\/list\.ts, failed/ })
    .waitFor();

  return [];
}

async function answers(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk);
  await use(console, "Command", ALLOW);
  await button(main, "No").waitFor();
  await settle(main);
  await button(main, "No").click();

  await console
    .getByText(/Answered “No”\.$/)
    .first()
    .waitFor();

  await use(console, "Edit", ALLOW);
  await button(main, "Yes").waitFor();
  await button(console, "Take back").click();
  await button(main, "Yes").waitFor({ state: "hidden" });
  await says(console, YOUR_TURN);

  return [];
}

async function speaks(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk);
  await console.getByLabel("Reply as the agent").focus();
  await console.keyboard.press("Enter");
  await console.keyboard.type("one");
  await console.keyboard.press("Shift+Enter");
  await console.keyboard.type("two");

  const held = await console.getByLabel("Reply as the agent").inputValue();

  await console.keyboard.press("Enter");
  await rows(main).getByText("two").last().waitFor();

  const text = await textOf(main);

  return [
    ...same("a reply of two lines", held, "one\ntwo"),
    ...same("the reply in Harness", /one\s+two/.test(text), true),
    ...same("rows after an empty reply", await rows(main).count(), 2),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  return allOf({
    "every tool": checkedOnDesk({ browser }, everyTool),
    "every refusal": checkedOnDesk({ browser }, everyRefusal),
    finishes: checkedOnDesk({ browser }, finishes),
    answers: checkedOnDesk({ browser }, answers),
    speaks: checkedOnDesk({ browser }, speaks),
  });
}
