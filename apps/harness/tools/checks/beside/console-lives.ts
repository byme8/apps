import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { settle, untilFocused } from "../support/acting";
import { allOf, checkedOnDesk } from "../support/console/desk";
import {
  ask,
  button,
  type Desk,
  endAs,
  field,
  openForm,
  play,
  reply,
  REPLY_FIELD,
  says,
  textOf,
  use,
  YOUR_TURN,
} from "../support/console/moves";
import { newThread, openThread, same } from "../support/threads";

type Way = { name: string; says: string; harness: string; hasRetry: boolean };

const START = "Send a message in Harness, or play a scenario.";
const SECOND_AGENT = { HARNESS_FAKE_SECOND: "ready" };

const WAYS: Way[] = [
  { name: "Token limit", says: "Turn ended: token limit.", harness: "", hasRetry: false },
  { name: "Too many turns", says: "Turn ended: too many turns.", harness: "", hasRetry: false },
  { name: "Refusal", says: "Turn ended: refusal.", harness: "", hasRetry: false },
  {
    name: "Sign-in error",
    says: "Turn ended: sign-in error.",
    harness: "The login has expired.",
    hasRetry: true,
  },
  {
    name: "Agent error",
    says: "Turn ended: agent error.",
    harness: "The service is overloaded.",
    hasRetry: true,
  },
  {
    name: "Crash",
    says: "The session has crashed. Press Retry in Harness.",
    harness: "The process has ended with the code 134.",
    hasRetry: true,
  },
  {
    name: "Server exit",
    says: "The server has exited. Press Retry in Harness.",
    harness: "",
    hasRetry: true,
  },
];

async function everyEnd(desk: Desk): Promise<string[]> {
  const { console, main } = desk;
  const faults: string[] = [];

  for (const { name, says: line, harness, hasRetry } of WAYS) {
    await ask(desk, `End with ${name}`);
    await endAs(desk, name);
    await says(console, line);
    await main.getByText(harness).last().waitFor();

    if (hasRetry) {
      const isOff = await field(console, REPLY_FIELD).getAttribute("aria-disabled");

      faults.push(...same(`${name}: the reply is off`, isOff === "true", /exit|Crash/.test(name)));
      await button(main, "Retry").click();
      await button(main, "Retry").waitFor({ state: "hidden" });
      await console.getByText(START).waitFor();
    }
  }

  return faults;
}

async function pauses({ console, main }: Desk): Promise<string[]> {
  const hold = console.getByLabel("Pause after this many steps");

  await hold.fill("1");
  await hold.press("Enter");
  await button(console, "Fast").click();
  await play(console, "Tools", "plan");
  await says(console, "Paused in plan.");
  await main.getByText("This takes three steps.").waitFor();

  const before = (await textOf(main)).includes("Measure the rows again after a resize");

  await button(console, "Next step").click();
  await main.getByText("Measure the rows again after a resize").first().waitFor();
  await says(console, "Paused in plan.");
  await button(console, "Take over").click();
  await says(console, YOUR_TURN);
  await field(console, REPLY_FIELD).focus();
  await reply({ console, main });
  await button(console, "End turn").click();
  await says(console, "Turn ended.");
  await play(console, "Tools", "plan");
  await says(console, "Paused in plan.");
  await button(console, "Continue").click();
  await main.getByText("All three steps are done.").waitFor();
  await says(console, "Turn ended.");

  return same("the second step before Next step", before, false);
}

async function switches(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk, "First");
  await play(console, "Threads", "steps").catch(() => undefined);
  await button(console, "Stop playing").waitFor();

  await newThread(main);
  await says(console, "No session is running.");
  await untilFocused(console, REPLY_FIELD);

  const isLeft = await button(console, "Stop playing").count();

  await ask(desk, "Second");
  await field(console, REPLY_FIELD).fill("half a reply");
  await (await openForm(console, "Read")).getByLabel("File", { exact: true }).fill("b.ts");
  await openThread(main, "First");
  await button(console, "Stop playing").click();
  await says(console, YOUR_TURN);

  const typed = await field(console, REPLY_FIELD).inputValue();
  const log = await textOf(console);

  await openThread(main, "Second");
  await console.getByLabel("File", { exact: true }).waitFor();

  const kept = await console.getByLabel("File", { exact: true }).inputValue();
  const half = await field(console, REPLY_FIELD).inputValue();

  return [
    ...same("a scenario of another thread", isLeft, 0),
    ...same("the reply of another thread", typed, ""),
    ...same("the log of First", /You played steps\./.test(log) && !/\nSecond\n/.test(log), true),
    ...same("the form of Second", kept, "b.ts"),
    ...same("the reply of Second", half, "half a reply"),
  ];
}

async function remove(main: Page): Promise<void> {
  await main.locator('[data-row^="t:"][aria-selected="true"]').focus();
  await main.keyboard.press("Delete");
  await button(main, "Remove").click();
}

async function removes(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await play(console, "Threads", "steps");
  await button(console, "Stop playing").waitFor();
  await remove(main);
  await button(console, "Stop playing").waitFor({ state: "hidden" });
  await settle(console);

  const text = await textOf(console);

  return same("words of the removed thread", /steps\n?\s*·|You played/.test(text), false);
}

async function changesHands(desk: Desk): Promise<string[]> {
  const { console, main } = desk;

  await ask(desk);
  await reply(desk);
  await button(console, "End turn").click();
  await says(console, "Turn ended.");
  await main.getByRole("button", { name: /^Options/ }).click();
  await main.getByRole("option", { name: "Second fake agent" }).click();
  await main.getByRole("option", { name: "Second Wide" }).click();
  await main.keyboard.press("Escape");
  await console.getByText(/· Second fake agent$/).waitFor();
  await says(console, "No session is running.");
  await use(console, "Read", "Run");
  await says(console, "A new session of Second fake agent has started.");
  await says(console, START);
  await ask(desk, "And now?");
  await reply(desk);

  return [];
}

export function check(browser: Browser): Promise<string[]> {
  const env = SECOND_AGENT;

  return allOf({
    "every way to end": checkedOnDesk({ browser }, everyEnd),
    "a pause": checkedOnDesk({ browser }, pauses),
    "another thread": checkedOnDesk({ browser }, switches),
    "a removed thread": checkedOnDesk({ browser }, removes),
    "another agent": checkedOnDesk({ browser, env }, changesHands),
  });
}
