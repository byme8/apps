import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../tools/snapshot";
import { consoleScenes } from "./console-scenes";
import { choosingScenes } from "./scenes/choosing";
import { detailsScenes } from "./scenes/details";
import { foldingScenes } from "./scenes/folding";
import { groupScenes } from "./scenes/groups";
import { inputScenes } from "./scenes/input";
import { messageScenes } from "./scenes/messages";
import { notesScenes } from "./scenes/notes";
import { optionScenes } from "./scenes/options";
import { queueScenes } from "./scenes/queue";
import { settingsScenes } from "./scenes/settings";
import { settledScenes } from "./scenes/settled/scenes";
import { threadScenes } from "./scenes/threads";
import { titleScenes } from "./scenes/title/scenes";
import { togetherScenes } from "./scenes/together";
import { topicScenes } from "./scenes/topics";
import { treeScenes } from "./scenes/tree";

const FOLDER = "/tmp/harness-demo";

type Appearance = "light" | "dark";
type Played = { name: string; message: string; steps?: string[] };

const STEP_SEPARATOR = "\u001f";
const CAN_TAKE_STEPS = process.platform !== "win32";

const ALL_TOOLS =
  "Read 1 file, changed 3 files, searched 1 time, ran 1 command, used 4 tools and fetched 1 page";

function opening(row: string): string[] {
  return [`press pressable "${ALL_TOOLS}"`, `press pressable "${row}"`];
}

const EVERY: Played[] = [
  { name: "start", message: "" },
  { name: "unknown", message: "What can you do?" },
  { name: "reply", message: "reply" },
  { name: "reply-code-hover", message: "reply", steps: ['hover icon button "U+E1CA"'] },
  { name: "think", message: "think" },
  { name: "background", message: "background" },
  { name: "edit", message: "edit" },
  { name: "edit-no", message: "edit no" },
  { name: "create", message: "create" },
  { name: "command", message: "command" },
  { name: "failure", message: "failure yes" },
  { name: "plan", message: "plan" },
  { name: "tools", message: "tools" },
  { name: "tools-open", message: "tools", steps: [`press pressable "${ALL_TOOLS}"`] },
  { name: "tools-read", message: "tools", steps: opening("Read src/list/scroll.rs") },
  { name: "tools-edit", message: "tools", steps: opening("Edit src/list/scroll.rs") },
  { name: "tools-command", message: "tools", steps: opening("ls src/list") },
  { name: "permissions", message: "permissions" },
  { name: "question", message: "question" },
  { name: "questions", message: "questions" },
  { name: "questions-yes", message: "questions yes" },
  { name: "withdrawn", message: "withdrawn" },
  { name: "planmode", message: "planmode" },
  { name: "limit", message: "limit" },
  { name: "refusal", message: "refusal" },
  { name: "error", message: "error" },
  { name: "signin", message: "signin" },
  { name: "crash", message: "crash" },
  { name: "exit", message: "exit" },
];

const PLAYED = EVERY.filter(({ steps }) => CAN_TAKE_STEPS || !steps);

const IN_DARK = new Set([
  "reply",
  "edit",
  "tools",
  "tools-open",
  "tools-read",
  "tools-edit",
  "tools-command",
  "command",
  "permissions",
  "questions",
  "crash",
]);

function scene({ name, message, steps }: Played, appearance: Appearance): Scene {
  return {
    name: appearance === "dark" ? `${name}-dark` : name,
    args: ["--fake", "--no-console", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: appearance,
      HARNESS_DATA_DIR: join(scratch, "data"),
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(message ? { HARNESS_DEV_PROMPT: message } : {}),
      ...(steps ? { UI_KIT_SNAPSHOT_STEPS: steps.join(STEP_SEPARATOR) } : {}),
    }),
    prepare: () => {
      mkdirSync(FOLDER, { recursive: true });
    },
  };
}

function withOneAgent(scene: Scene): Scene {
  const { env } = scene;

  return {
    ...scene,
    env: (scratch) => ({ HARNESS_FAKE_SECOND: "none", ...env?.(scratch) }),
  };
}

const ALL: Scene[] = [
  ...PLAYED.map((played) => scene(played, "light")),
  ...PLAYED.filter(({ name }) => IN_DARK.has(name)).map((played) => scene(played, "dark")),
  ...threadScenes,
  ...titleScenes,
  ...togetherScenes,
  ...messageScenes,
  ...choosingScenes,
  ...foldingScenes,
  ...treeScenes,
  ...detailsScenes,
  ...notesScenes,
  ...topicScenes,
  ...groupScenes,
  ...settledScenes,
  ...queueScenes,
  ...inputScenes,
  ...optionScenes,
  ...settingsScenes,
  ...consoleScenes,
];

export const scenes = ALL.map(withOneAgent);
