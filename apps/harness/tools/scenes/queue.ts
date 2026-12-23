import { mkdirSync } from "node:fs";
import { join } from "node:path";
import sharp from "sharp";
import type { Scene } from "../../../../tools/snapshot";
import { usedBefore } from "./age";
import { type Seed, writeSeed } from "./seed";

type Message = { text: string; images?: string[] };

type Shown = {
  name: string;
  text?: string;
  queue?: Message[];
  isSteering?: boolean;
  isWorking?: boolean;
  size?: string;
  steps?: string[];
  isDark?: boolean;
};

const DATA = "data";
const FOLDER = "/tmp/harness-queue";
const SMALLEST = "480x360";
const STEP_SEPARATOR = "\u001f";
const IN_TURN = "permissions";
const MENU = 'press icon button "U+E136"';
const EDIT = 'press icon button "U+E3B4"';
const REMOVE = 'press icon button "U+E4F6"';
const STEER_NOW = 'press quiet button "Steer now"';
const IMAGES = ["1-1.png", "1-2.png"];
const NEXT = "Then run the tests again";

const THREE = [
  "Rename the handler to onSubmit",
  "Add a test for an empty password, and one for a password that is longer than the column " +
    "the table keeps it in, because that is where the last release went wrong",
  NEXT,
];

const CITED = [
  "**Citation 1**, from your reply:",
  "",
  "> The form lost its submit handler.",
  "",
  "When was it lost?",
  "",
  "**Message:**",
  "",
  "Look at the history of the file",
].join("\n");

const HELD: Message[] = THREE.map((text) => ({ text }));

const WITH_PARTS: Message[] = [
  { text: CITED },
  { text: "Compare the two screenshots", images: IMAGES },
  { text: "", images: IMAGES.slice(0, 1) },
];

const MANY: Message[] = Array.from({ length: 12 }, (_, at) => ({ text: `Step ${at + 1}` }));

function focus(text = ""): string {
  return `press text field "Message" = "${text}"`;
}

const WAITING = THREE.flatMap((text) => [focus(), `type ${text}`, "key enter"]);

const SHOWN: Shown[] = [
  { name: "queue-waiting", isWorking: true, steps: WAITING },
  { name: "queue-waiting-dark", isWorking: true, steps: WAITING, isDark: true },
  { name: "queue-waiting-smallest", isWorking: true, steps: WAITING, size: SMALLEST },
  { name: "queue-editing", isWorking: true, steps: [...WAITING, EDIT] },
  { name: "queue-editing-dark", isWorking: true, steps: [...WAITING, EDIT], isDark: true },
  { name: "queue-edited", isWorking: true, steps: [...WAITING, EDIT, "type , now", "key enter"] },
  { name: "queue-removed", isWorking: true, steps: [...WAITING, REMOVE] },
  { name: "queue-held", queue: HELD },
  { name: "queue-held-dark", queue: HELD, isDark: true },
  { name: "queue-held-smallest", queue: HELD, size: SMALLEST },
  { name: "queue-held-many", queue: MANY },
  { name: "queue-held-parts", queue: WITH_PARTS },
  { name: "queue-held-sent", queue: HELD, steps: ['press row action "Send next"'] },
  { name: "queue-button-stop", isWorking: true },
  { name: "queue-button-queue", isWorking: true, text: NEXT },
  { name: "queue-button-queue-menu", isWorking: true, text: NEXT, steps: [MENU] },
  { name: "queue-button-steer", isWorking: true, isSteering: true, text: NEXT },
  { name: "queue-button-steer-menu", isWorking: true, isSteering: true, text: NEXT, steps: [MENU] },
  {
    name: "queue-button-steer-menu-dark",
    isWorking: true,
    isSteering: true,
    text: NEXT,
    steps: [MENU],
    isDark: true,
  },
  { name: "queue-button-smallest", isWorking: true, text: NEXT, size: SMALLEST },
  {
    name: "queue-steered",
    isWorking: true,
    isSteering: true,
    text: NEXT,
    steps: [focus(NEXT), "key enter"],
  },
  { name: "queue-steered-from-list", isWorking: true, queue: HELD, steps: [STEER_NOW] },
];

function hasUnsent({ text, queue }: Shown): boolean {
  return text !== undefined || queue !== undefined;
}

function seedOf(shown: Shown): Seed {
  const { text = "", queue = [], isSteering } = shown;

  if (!hasUnsent(shown)) {
    return { offeredIn: [FOLDER] };
  }

  const used = usedBefore({ minutes: 3 });

  return {
    sendMode: { fake: isSteering ? "steer" : "queue" },
    threads: [{ id: 1, folder: FOLDER, used, unsent: { text, queue } }],
    tabs: [{ thread: 1 }],
    activeTab: 1,
  };
}

async function writeImages(data: string): Promise<void> {
  const images = join(data, "images");

  mkdirSync(images, { recursive: true });

  for (const name of IMAGES) {
    await sharp({ create: { width: 320, height: 200, channels: 3, background: "#4f7cac" } })
      .png()
      .toFile(join(images, name));
  }
}

async function prepare(data: string, shown: Shown): Promise<void> {
  mkdirSync(FOLDER, { recursive: true });
  mkdirSync(data, { recursive: true });

  if (shown.queue === WITH_PARTS) {
    await writeImages(data);
  }

  writeSeed(data, seedOf(shown));
}

function scene(shown: Shown): Scene {
  return {
    name: shown.name,
    args: ["--fake", "--no-console", ...(hasUnsent(shown) ? [] : ["--folder", FOLDER])],
    env: (scratch) => ({
      A_APPEARANCE: shown.isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, DATA),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(shown.size ? { UI_KIT_SNAPSHOT_SIZE: shown.size } : {}),
      ...(shown.steps ? { UI_KIT_SNAPSHOT_STEPS: shown.steps.join(STEP_SEPARATOR) } : {}),
      ...(shown.isWorking ? { HARNESS_DEV_PROMPT: IN_TURN } : {}),
    }),
    prepare: (scratch) => prepare(join(scratch, DATA), shown),
  };
}

const CAN_TAKE_STEPS = process.platform !== "win32";

export const queueScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
