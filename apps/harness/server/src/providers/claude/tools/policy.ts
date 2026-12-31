import { execFile } from "node:child_process";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

import type { ClosedPath, Policy } from "../../../workers/types";
import { fileRulesFor } from "../permissions/file-rules";

const PROJECT_FILES = ["settings.json", "settings.local.json"];

const MANAGED: Partial<Record<NodeJS.Platform, string>> = {
  darwin: "/Library/Application Support/ClaudeCode/managed-settings.json",
  linux: "/etc/claude-code/managed-settings.json",
  win32: "C:\\Program Files\\ClaudeCode\\managed-settings.json",
};

const SCRATCHPAD: ClosedPath = {
  path: /(?:^|[\\/])claude-\d+[\\/](?:[^\s;|&"']*[\\/])?scratchpad(?:[\\/]|\b)/,
  reason:
    "[RULE-scratch-temp] the session scratchpad is not to be used. Use the system's temp " +
    "folder or dir, the folder of this run.",
};

function claudeFolder(): string {
  return process.env.CLAUDE_CONFIG_DIR || join(homedir(), ".claude");
}

function rootsOf(folder: string): Promise<string[]> {
  const args = ["rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir"];

  return new Promise((resolve) => {
    execFile("git", args, { cwd: folder, windowsHide: true }, (error, output) => {
      const [root, common] = output.trim().split(/\r?\n/);

      resolve(error || !root || !common ? [] : [root, dirname(common)]);
    });
  });
}

export async function policyFor(session: string, caller: string): Promise<Policy> {
  const own = claudeFolder();

  const folders = new Set([
    session,
    caller,
    ...(await rootsOf(session)),
    ...(await rootsOf(caller)),
  ]);

  const managed = MANAGED[process.platform];

  return {
    ruleFiles: [
      join(own, "settings.json"),
      ...[...folders].flatMap((folder) =>
        PROJECT_FILES.map((file) => join(folder, ".claude", file)),
      ),
      ...(managed ? [managed] : []),
    ],
    ownFolders: [own],
    closed: [SCRATCHPAD],
    fileRules: await fileRulesFor(session, caller),
  };
}
