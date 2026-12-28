import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, untilIdle } from "../app";
import {
  cite,
  controlOf,
  is,
  openOptions,
  SECOND,
  sentTo,
  shows,
  stackOf,
  thought,
  WIDE,
} from "../support/around";
import { playAll } from "../support/cases";
import { messageOf } from "../support/threads";

const THOUGHT = "I clear both in the same place";
const KNOWN = ["Fake Large, Fake agent", "Fake Small, Fake agent"];

function rows(page: Page): Promise<string[]> {
  const picker = page.getByRole("dialog", { name: "Options" });

  return picker
    .getByRole("listbox", { name: "Model" })
    .getByRole("option")
    .evaluateAll((all) => all.map((row) => row.getAttribute("aria-label") ?? ""));
}

async function picked(page: Page): Promise<string[]> {
  await thought(page);
  await cite(page, THOUGHT, "Why?");
  await messageOf(page).fill("half a thought");

  const picker = await openOptions(page);

  const faults = await is("before", () => rows(page), [
    ...KNOWN,
    "Default model, Second fake agent",
  ]);

  await picker.getByRole("option", { name: "Default model, Second fake agent" }).click();

  const chosen = picker.getByRole("option", { name: "Default model", selected: true });

  faults.push(
    ...(await is("it stays open with the pick", () => chosen.count(), 1)),
    ...(await is("nothing of the first agent", () => picker.getByText("Effort").count(), 0)),
  );

  return faults;
}

async function beforeItsModels(page: Page, { room }: App): Promise<string[]> {
  const faults = await picked(page);

  await page.keyboard.press("Escape");

  faults.push(
    ...(await is("what is typed stays", () => messageOf(page).inputValue(), "half a thought")),
    ...(await is("what is cited stays", () => stackOf(page).count(), 1)),
    ...(await is("nothing is started", () => sentTo(room, "second").length, 0)),
  );

  await page.getByRole("button", { name: "Send", exact: true }).click();
  await untilIdle(page, "I am a second fake agent");

  faults.push(
    ...(await is("its models are there", () => controlOf(page), "Options: Second Wide Normal")),
    ...(await is(
      "the note",
      shows(page, /^Sent 3 earlier entries of .* to Second fake agent\.$/),
      true,
    )),
  );

  await openOptions(page);

  return [
    ...faults,
    ...(await is("both know theirs", () => rows(page), [
      "Second Wide, Second fake agent",
      "Second Small, Second fake agent",
      ...KNOWN,
    ])),
  ];
}

export function check(browser: Browser): Promise<string[]> {
  const name = "before it has told its models";

  return playAll(browser, [{ name, start: SECOND, look: WIDE, play: beforeItsModels }]);
}
