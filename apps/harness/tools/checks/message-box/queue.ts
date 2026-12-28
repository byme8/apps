import type { Browser } from "../../../web/node_modules/@playwright/test";
import type { Waiting } from "../../../web/src/link/types";
import { box, QUEUE } from "../../../web/test/fixtures/message-box";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

const BUSY = { canSend: true, isBusy: true, goes: "queue", sendMode: "queue" } as const;
const STEERS = { ...QUEUE, hasSteering: true, canSteer: true };
const MANY = 12;
const SHARE = 0.3;
const AFTER_THE_WHEEL_MS = 800;
const A_SECOND_CLICK_MS = 500;
const CHOOSE = /^Choose what Enter does/;

function working(queue: Partial<Waiting> = {}) {
  return box({ ...BUSY, queue: { ...STEERS, ...queue } });
}

async function buttons({ page, field, button, heard, tell, is }: Stage): Promise<void> {
  const shown = async (): Promise<string[]> => {
    const names = ["Send", "Queue", "Steer", "Stop"];
    const counts = await Promise.all(names.map((name) => button(name).count()));

    return names.filter((_, at) => counts[at] === 1);
  };

  await is("at rest", shown, ["Send"]);
  tell(box(BUSY));
  await is("at work", shown, ["Stop"]);
  await field.click();
  await page.keyboard.type("more");
  await is("at work with text", shown, ["Queue", "Stop"]);
  tell(box({ ...BUSY, goes: "steer", sendMode: "steer" }));
  await is("steering", shown, ["Steer", "Stop"]);
  await is("the choice", () => button(CHOOSE).count(), 1);
  tell(box({ ...BUSY, sendMode: null }));
  await is("no choice without steering", () => button(CHOOSE).count(), 0);
  await page.keyboard.press("Enter");
  await is("sent", () => heard().filter(({ kind }) => kind === "send").length, 1);
}

async function chosen({ page, field, button, acts, is }: Stage): Promise<void> {
  await field.click();
  await page.keyboard.type("more");
  await button(CHOOSE).click();
  await page.getByRole("menuitemradio", { name: /^Steer: / }).click();
  await is("told", acts, [{ kind: "pickSendMode", mode: "steer" }]);
  await is("the focus", hasFocus(field), true);
  await button(CHOOSE).click();
  await is("the open menu", () => page.getByRole("menu").count(), 1);
  await page.keyboard.press("Escape");
  await is("the menu", () => page.getByRole("menu").count(), 0);
  await is("the focus after Escape", hasFocus(field), true);
  await button(CHOOSE).click();
  await is("the menu again", () => page.getByRole("menu").count(), 1);
  await page.waitForTimeout(A_SECOND_CLICK_MS);
  await button(CHOOSE).click();
  await is("the focus after a second click", hasFocus(field), true);
  await is("the text", valueOf(field), "more");
}

async function acted({ page, field, button, acts, is }: Stage): Promise<void> {
  await is("the count", () => page.getByRole("region", { name: "3 waiting" }).count(), 1);
  await is("what comes with one", () => page.getByText("1 citation, 2 images").count(), 1);
  await is("from whom", () => page.getByText("From \u201cParser\u201d").count(), 1);
  await is("no edit of one from an agent", () => button("Edit waiting message 3").count(), 0);
  await button("Steer waiting message 2 now").click();
  await is("the focus", hasFocus(field), true);
  await button("Remove waiting message 1").click();

  await is("told", acts, [
    { kind: "steerNow", key: 2 },
    { kind: "removeWaiting", key: 1 },
  ]);
}

async function edited(stage: Stage, key: "Enter" | "Escape"): Promise<void> {
  const { page, field, button, acts, tell, is } = stage;
  const waiting = page.getByRole("textbox", { name: "Waiting message" });

  await button("Edit waiting message 1").click();
  await is("told", acts, [{ kind: "edit", key: 1 }]);
  tell(working({ editing: { key: 1, text: "Then run the tests" } }));
  await is("the focus", hasFocus(waiting), true);

  await is(
    "the second cannot be edited",
    () => button("Edit waiting message 2").isEnabled(),
    false,
  );

  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("twice");

  await is("told while typing", () => acts().at(-1), {
    kind: "typeEdit",
    key: 1,
    text: "Then run the tests\ntwice",
  });

  await page.keyboard.press(key);
  const text = "Then run the tests\ntwice";

  const end =
    key === "Enter" ? { kind: "keepEdit", key: 1, text } : { kind: "restoreEdit", key: 1 };

  await is("told at the end", () => JSON.stringify(acts().at(-1)), JSON.stringify(end));
  tell(working());
  await is("the field is gone", () => waiting.count(), 0);
  await is("the focus after it", hasFocus(field), true);
}

async function held({ page, field, button, acts, tell, is }: Stage): Promise<void> {
  const why = "Nothing is sent until you press Send next.";

  tell(box({ canSend: true, queue: { ...QUEUE, isHeld: true, why } }));
  await is("the count", () => page.getByText("3 waiting, held").count(), 1);
  await is("Send next can be pressed", () => button("Send next").isEnabled(), false);
  tell(box({ canSend: true, queue: { ...QUEUE, isHeld: true, why, canSendNext: true } }));
  await is("no steering", () => button(/^Steer waiting/).count(), 0);
  await button("Send next").click();
  await is("told", acts, [{ kind: "sendNext" }]);
  await is("the focus", hasFocus(field), true);
}

async function many({ page, field, button, acts, tell, is }: Stage): Promise<void> {
  const messages = Array.from({ length: MANY }, (_, at) => {
    return { key: at + 1, text: `Message ${at + 1}`, about: null, canEdit: true };
  });

  tell(working({ messages }));

  const list = page.getByRole("region", { name: `${MANY} waiting` });

  await is(
    "at most the share of the window",
    () => list.evaluate((one, most) => one.clientHeight <= innerHeight * most + 1, SHARE),
    true,
  );

  await list.hover();
  await page.mouse.wheel(0, 4_000);

  const last = button(`Remove waiting message ${MANY}`);
  const top = async (): Promise<number> => (await last.boundingBox())?.y ?? 0;
  const under = (await field.boundingBox())?.y ?? 0;

  await is("the last is in view", async () => (await top()) < under, true);
  await page.waitForTimeout(AFTER_THE_WHEEL_MS);

  const { x = 0, y = 0, width = 0 } = (await last.boundingBox()) ?? {};

  await page.mouse.click(x + width / 2, y + width / 2);
  await is("told", acts, [{ kind: "removeWaiting", key: MANY }]);
}

const CASES: StubCase[] = [
  { name: "buttons", changes: [box({ canSend: true })], play: buttons },
  { name: "choice", changes: [box(BUSY)], play: chosen },
  { name: "acts", changes: [working()], play: acted },
  { name: "edit kept", changes: [working()], play: (stage) => edited(stage, "Enter") },
  { name: "edit left", changes: [working()], play: (stage) => edited(stage, "Escape") },
  { name: "held", changes: [working()], play: held },
  { name: "many", changes: [working()], play: many },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
