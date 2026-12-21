import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../tools/snapshot";
import { consoleScenes } from "./console-scenes";

const FOLDER = "/tmp/harness-demo";

type Appearance = "light" | "dark";
type Played = { name: string; message: string };

const PLAYED: Played[] = [
  { name: "start", message: "" },
  { name: "unknown", message: "What can you do?" },
  { name: "reply", message: "reply" },
  { name: "think", message: "think" },
  { name: "long", message: "long" },
  { name: "background", message: "background" },
  { name: "edit", message: "edit" },
  { name: "edit-no", message: "edit no" },
  { name: "create", message: "create" },
  { name: "command", message: "command" },
  { name: "failure", message: "failure yes" },
  { name: "plan", message: "plan" },
  { name: "tools", message: "tools" },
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

const IN_DARK = new Set(["reply", "edit", "tools", "permissions", "questions", "crash"]);

function scene({ name, message }: Played, appearance: Appearance): Scene {
  return {
    name: appearance === "dark" ? `${name}-dark` : name,
    args: ["--fake", "--no-console", "--folder", FOLDER],
    env: (scratch) => ({
      A_APPEARANCE: appearance,
      HARNESS_SCENARIOS: join(scratch, "scenarios"),
      HARNESS_FAKE_SPEED: "fast",
      ...(message ? { HARNESS_DEV_PROMPT: message } : {}),
    }),
    prepare: () => {
      mkdirSync(FOLDER, { recursive: true });
    },
  };
}

export const scenes: Scene[] = [
  ...PLAYED.map((played) => scene(played, "light")),
  ...PLAYED.filter(({ name }) => IN_DARK.has(name)).map((played) => scene(played, "dark")),
  ...consoleScenes,
];
