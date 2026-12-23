import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import sharp from "sharp";
import type { Scene } from "../../../../tools/snapshot";
import { usedBefore } from "./age";
import { type Seed, type Talk, writeSeed } from "./seed";

type Unsent = { text?: string; images?: string[] };

type Shown = {
  name: string;
  folder?: string;
  unsent?: Unsent;
  isKept?: boolean;
  message?: string;
  size?: string;
  steps?: string[];
  isDark?: boolean;
};

const DATA = "data";
const FOLDER = "/tmp/harness-input";
const MANY = "/tmp/harness-input-many";
const MANY_FILES = 50_001;
const EMPTY_BLOB = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const STEP_SEPARATOR = "\u001f";
const SESSION = "fake-input";
const BROKEN = "1-9.png";
const MOST_IMAGES = 20;
const WITH_PICTURE = "Compare it with @notes.txt";
const PICTURE = "1-1.png";

const TALK: Talk = [
  { said: WITH_PICTURE, images: [PICTURE] },
  { event: "text", data: { messageId: "a1", text: "They say the same." } },
];

const KEPT = { title: WITH_PICTURE, session: SESSION, talk: TALK, started: true, settled: true };

const FILES = ["notes.txt", "my file.txt", "файл.txt", "src/login.ts", "src/list/rows.ts"];

const SIZES = [
  { width: 320, height: 200, background: "#4f7cac" },
  { width: 120, height: 240, background: "#c2703d" },
  { width: 200, height: 200, background: "#5f8f4e" },
];

const MANY_IMAGES = Array.from({ length: MOST_IMAGES }, (_, at) => `1-${at + 1}.png`);

function focus(text = ""): string {
  return `press text field "Message" = "${text}"`;
}

function typing(text: string): string[] {
  return [focus(), `type ${text}`];
}

const SHOWN: Shown[] = [
  { name: "input-commands", steps: typing("/") },
  { name: "input-commands-dark", steps: typing("/"), isDark: true },
  { name: "input-commands-filtered", steps: typing("/re") },
  { name: "input-commands-added", message: "commands", steps: typing("/") },
  { name: "input-command-hint", steps: [...typing("/pl"), "key enter"] },
  { name: "input-command-unknown", steps: typing("/nothing") },
  { name: "input-files", steps: typing("Look at @") },
  { name: "input-files-dark", steps: typing("Look at @"), isDark: true },
  { name: "input-files-second", steps: [...typing("Look at @"), "key down"] },
  { name: "input-files-picked", steps: [...typing("Look at @my"), "key enter"] },
  { name: "input-files-no-match", steps: typing("@zzzz") },
  { name: "input-files-closed", steps: [...typing("@no"), "key escape"] },
  { name: "input-files-capped", folder: MANY, steps: typing("@") },
  { name: "input-files-smallest", size: "480x360", steps: typing("@") },
  { name: "input-image", unsent: { text: WITH_PICTURE, images: ["1-1.png"] } },
  { name: "input-image-dark", unsent: { images: ["1-1.png"] }, isDark: true },
  { name: "input-image-broken", unsent: { images: ["1-1.png", BROKEN] } },
  { name: "input-images-many", unsent: { images: MANY_IMAGES } },
  { name: "input-images-smallest", unsent: { images: MANY_IMAGES }, size: "480x360" },
  {
    name: "input-sent",
    unsent: { text: WITH_PICTURE, images: ["1-1.png"] },
    steps: [focus(WITH_PICTURE), "key enter"],
  },
  { name: "input-replayed", isKept: true },
];

function seedOf({ folder = FOLDER, unsent, isKept }: Shown): Seed {
  if (!unsent && !isKept) {
    return { offeredIn: [folder] };
  }

  const kept = isKept ? KEPT : {};
  const thread = { id: 1, folder, used: usedBefore({ minutes: 3 }), unsent, ...kept };

  return { threads: [thread], tabs: [{ thread: 1 }], activeTab: 1 };
}

function argsOf({ folder = FOLDER, unsent, isKept }: Shown): string[] {
  const draft = unsent || isKept ? [] : ["--folder", folder];

  return ["--fake", "--no-console", ...draft];
}

function writeFolder(): void {
  for (const file of FILES) {
    const path = join(FOLDER, file);

    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, "");
  }
}

function writeManyFiles(): void {
  const names = Array.from({ length: MANY_FILES }, (_, at) => `src/file-${at}.ts`);
  const index = names.map((name) => `100644 ${EMPTY_BLOB}\t${name}\n`).join("");

  mkdirSync(MANY, { recursive: true });
  Bun.spawnSync(["git", "init", "--quiet"], { cwd: MANY });
  Bun.spawnSync(["git", "update-index", "--index-info"], { cwd: MANY, stdin: Buffer.from(index) });
}

async function writeImages(data: string, names: string[]): Promise<void> {
  const images = join(data, "images");

  mkdirSync(images, { recursive: true });

  for (const [at, name] of names.entries()) {
    const path = join(images, name);

    if (name === BROKEN) {
      writeFileSync(path, "this is not a picture");
    } else {
      const { width, height, background } = SIZES[at % SIZES.length]!;

      await sharp({ create: { width, height, channels: 3, background } })
        .png()
        .toFile(path);
    }
  }
}

async function prepare(data: string, shown: Shown): Promise<void> {
  writeFolder();

  if (shown.folder === MANY) {
    writeManyFiles();
  }

  mkdirSync(data, { recursive: true });
  await writeImages(data, shown.isKept ? [PICTURE] : (shown.unsent?.images ?? []));
  writeSeed(data, seedOf(shown));
}

function scene(shown: Shown): Scene {
  return {
    name: shown.name,
    args: argsOf(shown),
    env: (scratch) => ({
      A_APPEARANCE: shown.isDark ? "dark" : "light",
      HARNESS_DATA_DIR: join(scratch, DATA),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(shown.size ? { UI_KIT_SNAPSHOT_SIZE: shown.size } : {}),
      ...(shown.steps ? { UI_KIT_SNAPSHOT_STEPS: shown.steps.join(STEP_SEPARATOR) } : {}),
      ...(shown.message ? { HARNESS_DEV_PROMPT: shown.message } : {}),
    }),
    prepare: (scratch) => prepare(join(scratch, DATA), shown),
  };
}

const CAN_TAKE_STEPS = process.platform !== "win32";

export const inputScenes: Scene[] = SHOWN.filter(({ steps }) => CAN_TAKE_STEPS || !steps).map(
  scene,
);
