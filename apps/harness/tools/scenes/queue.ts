import type { Page } from "../../web/node_modules/@playwright/test";
import { say } from "../checks/app";
import { allow, panelOf } from "../checks/support/acting";
import { ENTRIES, FOOT, MESSAGE_BOX, QUEUE, type Subject } from "../pictures/subjects";
import type { Scene } from "../snapshots";

type Step = (page: Page) => Promise<void>;
type Shown = { name: string; subject?: Subject; steps: Step[]; isSmallest?: boolean };

const TALL = { width: 1000, height: 960 };
const SMALLEST = { width: 480, height: 360 };
const CHOOSE = /^Choose what Enter does/;
const NEXT = "Then run the tests again";
const MANY = 12;

const THREE = [
  "Rename the handler to onSubmit",
  "Add a test for an empty password, and one for a password that is longer than the column " +
    "the table keeps it in, because that is where the last release went wrong",
  NEXT,
];

function press(name: string | RegExp): Step {
  return (page) => page.getByRole("button", { name }).first().click();
}

function typing(text: string): Step {
  return async (page) => {
    await page.getByRole("textbox", { name: "Message", exact: true }).click();
    await page.keyboard.type(text);
  };
}

function key(name: string): Step {
  return (page) => page.keyboard.press(name);
}

function waits(texts: string[]): Step {
  return async (page) => {
    for (const text of texts) {
      await typing(text)(page);
      await page.getByRole("button", { name: "Queue", exact: true }).waitFor();
      await key("Enter")(page);
      await page.getByRole("button", { name: "Queue", exact: true }).waitFor({ state: "hidden" });
    }
  };
}

const steers: Step = async (page) => {
  await press(CHOOSE)(page);
  await page.getByRole("menuitemradio", { name: /^Steer: / }).click();
  await page.getByRole("button", { name: "Steer", exact: true }).waitFor();
  await page.locator("textarea:focus").waitFor();
};

const delivered: Step = async (page) => {
  await allow(page);
  await allow(page);
  await page.getByText("Delivered", { exact: true }).waitFor();
};

const held: Step = async (page) => {
  await press("Stop")(page);
  await page.getByText(/waiting, held$/).waitFor();
};

const editing: Step = async (page) => {
  await press("Edit waiting message 1")(page);
  await page.getByRole("textbox", { name: "Waiting message" }).waitFor();
};

const WAITING = [waits(THREE)];
const HELD = [waits(THREE), held];
const NUMBERED = Array.from({ length: MANY }, (_, at) => `Step ${at + 1}`);

const SHOWN: Shown[] = [
  { name: "queue-waiting", steps: WAITING },
  { name: "queue-waiting-smallest", subject: [FOOT], steps: WAITING, isSmallest: true },
  { name: "queue-editing", steps: [...WAITING, editing] },
  {
    name: "queue-edited",
    steps: [...WAITING, editing, (page) => page.keyboard.type(", now"), key("Enter")],
  },
  { name: "queue-removed", steps: [...WAITING, press("Remove waiting message 1")] },
  { name: "queue-held", steps: HELD },
  { name: "queue-held-smallest", steps: HELD, isSmallest: true },
  { name: "queue-held-many", steps: [waits(NUMBERED), held] },
  { name: "queue-held-sent", subject: [ENTRIES], steps: [...HELD, press("Send next")] },
  { name: "queue-button-stop", steps: [] },
  { name: "queue-button-queue", steps: [typing(NEXT)] },
  { name: "queue-button-queue-menu", steps: [typing(NEXT), press(CHOOSE)] },
  { name: "queue-button-steer", steps: [typing(NEXT), steers] },
  { name: "queue-button-steer-menu", steps: [typing(NEXT), steers, press(CHOOSE)] },
  { name: "queue-button-smallest", steps: [typing(NEXT)], isSmallest: true },
  { name: "queue-steered", subject: [ENTRIES, FOOT], steps: [typing(NEXT), steers, key("Enter")] },
  {
    name: "queue-steered-delivered",
    subject: [ENTRIES],
    steps: [typing(NEXT), steers, key("Enter"), delivered],
  },
  { name: "queue-steered-from-list", steps: [...WAITING, press("Steer waiting message 1 now")] },
];

const IN_DARK = ["queue-waiting", "queue-editing", "queue-held", "queue-button-steer-menu"];

function scene({ name, subject, steps, isSmallest }: Shown, isDark: boolean): Scene {
  return {
    name: isDark ? `${name}-dark` : name,
    appearance: isDark ? "dark" : "light",
    subject: subject ?? [name.startsWith("queue-button") ? MESSAGE_BOX : QUEUE],
    look: isSmallest ? SMALLEST : TALL,
    play: async (page) => {
      await say(page, "permissions");
      await panelOf(page).waitFor();

      for (const step of steps) {
        await step(page);
      }

      if (!name.endsWith("-menu")) {
        await page.mouse.move(0, 0);
      }
    },
  };
}

export const scenes: Scene[] = [
  ...SHOWN.map((shown) => scene(shown, false)),
  ...SHOWN.filter(({ name }) => IN_DARK.includes(name)).map((shown) => scene(shown, true)),
];
