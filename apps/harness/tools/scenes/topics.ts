import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../../tools/snapshot";
import { usedBefore } from "./age";
import { type Part, type Talk, writeSeed } from "./seed";

type Appearance = "light" | "dark";

type Shown = {
  name: string;
  talk: Talk;
  steps?: string[];
  isForgotten?: boolean;
};

const HOME = "/tmp/harness-demo";
const STEP_SEPARATOR = "\u001f";
const CAN_TAKE_STEPS = process.platform !== "win32";
const APPEARANCES: Appearance[] = ["light", "dark"];

const NEXT = "Which column does the list sort by first?";

const NOTE =
  "Sent 96 earlier entries of this conversation to Fake agent, 58 of them compacted into 2 topics.";

const TURNS = 48;
const LONG_REPLY = "The rows keep their heights until the window changes its width. ".repeat(32);

const PARTS: Part[] = [
  {
    title: "Login page",
    ranges: [[1, 22]],
    got: "mention",
    text: "The form lost its submit handler; the handler is back and the page works.",
  },
  {
    title: "Rounding of the prices",
    ranges: [[23, 58]],
    got: "text",
    text: [
      'The user wants "no rounding before the last step" [24].',
      "",
      "- `total` adds the exact amounts and rounds once [31]",
      "- The old helper `roundEach` is gone [45]",
    ].join("\n"),
  },
  {
    title: "Sorting of the list",
    ranges: [[59, 96]],
    got: "whole",
  },
];

function reply(id: string, text: string): Talk[number] {
  return { event: "text", data: { messageId: id, text } };
}

const LONG: Talk = Array.from({ length: TURNS }, (_, at) => [
  { said: at === 0 ? "Topic: Login page" : `Look at part ${at + 1} of the list` },
  reply(`a${at}`, LONG_REPLY),
]).flat();

const TOLD: Talk = [
  { said: "Sort the list by price, then by name" },
  reply(
    "a1",
    "The list sorts by price first. Rows with the same price are in the order of their names.",
  ),
  { said: NEXT },
  { context: NOTE, parts: PARTS },
  reply("a2", "By price. The name decides only between equal prices."),
];

const SHOWN: Shown[] = [
  {
    name: "topics-working",
    talk: LONG,
    isForgotten: true,
    steps: ['press text field "Message" = ""', `type ${NEXT}`, "key enter"],
  },
  { name: "topics-note", talk: TOLD },
  { name: "topics-open", talk: TOLD, steps: [`press pressable "${NOTE}"`] },
];

function scene({ name, talk, steps, isForgotten }: Shown, appearance: Appearance): Scene {
  return {
    name: appearance === "dark" ? `${name}-dark` : name,
    args: ["--fake", "--no-console"],
    env: (scratch) => ({
      A_APPEARANCE: appearance,
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      HARNESS_FAKE_SMALL: "never",
      ...(steps ? { UI_KIT_SNAPSHOT_STEPS: steps.join(STEP_SEPARATOR) } : {}),
    }),
    prepare: (scratch) => {
      const data = join(scratch, "data");

      const thread = {
        id: 1,
        folder: HOME,
        used: usedBefore({ minutes: 3 }),
        title: "Sort the list",
        session: "fake-topics",
        started: true,
        settled: true,
        isForgotten,
        talk,
      };

      mkdirSync(HOME, { recursive: true });
      mkdirSync(data, { recursive: true });
      writeSeed(data, { threads: [thread], tabs: [{ thread: 1 }], activeTab: 1 });
    },
  };
}

export const topicScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).flatMap(
  (shown) => APPEARANCES.map((appearance) => scene(shown, appearance)),
);
