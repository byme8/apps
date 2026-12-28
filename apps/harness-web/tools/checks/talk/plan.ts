import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../app";
import { settle } from "../support/acting";
import { type Case, playAll } from "../support/cases";
import { same } from "../support/threads";

type Seen = { count: string; steps: { name: string; sign: string; color: string }[] };

const STEPS = [
  "Read how the list keeps its heights",
  "Measure the rows again after a resize",
  "Run the tests of the list",
];

const HALF = [`${STEPS[0]}, done`, `${STEPS[1]}, in progress`, `${STEPS[2]}, not started`];
const WHOLE = STEPS.map((step) => `${step}, done`);

function planIn(card: Element): Seen {
  const steps = [...card.querySelectorAll("li")].map((step) => {
    const sign = step.querySelector("svg");

    return {
      name: step.getAttribute("aria-label") ?? "",
      sign: sign?.innerHTML ?? "",
      color: sign ? getComputedStyle(sign).color : "",
    };
  });

  return { count: card.querySelector("h3")?.textContent ?? "", steps };
}

async function eachSign(page: Page): Promise<string[]> {
  const card = page.getByRole("region", { name: "Plan", exact: true });

  await say(page, "plan");
  await card.getByText("1 of 3 done").waitFor();

  const half = await card.evaluate(planIn);

  await untilIdle(page, "All three steps are done.");
  await settle(page);

  const whole = await card.evaluate(planIn);
  const kinds = (of: "sign" | "color") => new Set(half.steps.map((step) => step[of])).size;

  return [
    ...same(
      "the steps on the way",
      half.steps.map(({ name }) => name),
      HALF,
    ),
    ...same("the signs that differ", kinds("sign"), HALF.length),
    ...same("the colours that differ", kinds("color"), HALF.length),
    ...same("the end", whole.count, "Plan3 of 3 done"),
    ...same(
      "the steps at the end",
      whole.steps.map(({ name }) => name),
      WHOLE,
    ),
    ...same("the plans", await card.count(), 1),
  ];
}

const CASES: Case[] = [{ name: "a plan", start: { speed: "real" }, play: eachSign }];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
