import { type HookCallbackMatcher, createSdkMcpServer, tool } from "@anthropic-ai/claude-agent-sdk";
import { z } from "zod";

import type { RunSettings } from "../../../workers/types";
import { type InSession, Workers } from "./workers/runs";
import { runOutput } from "./workers/run-output";

const SERVER = "harness_workers";
const LONGEST_CALL_MS = 24 * 60 * 60 * 1000;

export const RUN_WORKER = `mcp__${SERVER}__run_worker`;

export const NO_SHELL = [
  "Bash",
  "PowerShell",
  "Monitor",
  "mcp__plugin_a_worker",
  "mcp__*__execute_terminal_command",
];

export const ABOUT_WORKERS =
  "There is no Bash tool or other shell here. Every command, also a single one such as git " +
  "status, runs in a worker: a short TypeScript script given to run_worker. Where " +
  "instructions or a skill ask for Bash, use run_worker. Put the commands that belong " +
  "together into one script, with a step for each part, because the user approves each script " +
  "as a whole.";

const ABOUT_RUN =
  "Run commands as a short TypeScript script. This is the only way to run a command. The user " +
  "sees the script and approves it as a whole, once. The call answers when the script has " +
  'ended, or after a minute with "still running" and the id of the run. The run then goes ' +
  "on by itself, and its report comes to you as a message when it ends, once: do not wait for " +
  "it, ask for it or start it again, but go on with other work or end your turn. In a " +
  "sub-agent the call always waits for the end.\n" +
  "\n" +
  "The script is the body of an async function. These are globals; there are no imports, and " +
  "no other way to files or processes:\n" +
  "- sh(command, { cwd?, env?, timeout?, allowFail? }): runs one bash command in the folder " +
  "you work in. Gives { code, stdout, stderr, text, lines, json() }; text is stdout trimmed. " +
  "Fails on an exit code other than 0, which ends the script, unless allowFail is true. " +
  "timeout is in ms. It does not run what a function below does: sed, awk, cat, head, tail, " +
  "less, more, nl, tee, > file, heredocs, and code on the command line (python -c, node -e). " +
  "Such a refusal names the function: start again with it. It returns when the shell " +
  "exits; what it left in the background goes on until the run ends.\n" +
  "- step(name, () => ...): a named part, shown to the user with its time. Steps nest, and " +
  "run at the same time under Promise.all. Gives what the function gives.\n" +
  "- progress(done, total, label?): how far the present step is.\n" +
  "- log(...values): a line for the report.\n" +
  "- read(file), write(file, content), remove(file): paths are relative to the folder you " +
  "work in. write and replace work in the project and in dir.\n" +
  "- list(where?, { ignored? }): the paths of files. where is a file, a folder or a pattern " +
  'such as "src/**/*.md". Files that git ignores are left out, unless ignored is true.\n' +
  "- find(what, where?, { limit?, ignored? }): the lines that hold a text or match a RegExp. " +
  "where is as in list, or an array; a path that does not exist makes find fail, which ends " +
  "the script unless you catch it. Gives { matches: [{ file, line, text }], files, total, " +
  "skipped }; matches has at most limit (200) entries, files and total count all. Of an " +
  "indexed source file it gives at most 20 lines and a quarter of the file; cut names those " +
  "with more. forbidden counts files left out because the user's permission rules forbid to " +
  "read them.\n" +
  "- replace(file, what, by): replaces every match of a text or a RegExp, by a text or a " +
  "function. Gives the count; fails if there is none.\n" +
  "- path: Node's path module. dir: a folder of this run, for its own files.\n" +
  "\n" +
  "You get a report of at most 1,000 characters: the state, the times of the steps, log " +
  "lines, the returned value, and for a failure the end of the failing command's output. " +
  "Return or log only what you need, and pick it out of long output in the script. run_output " +
  "reads more of what a command printed; it takes the id of the run and the number of the " +
  "command.\n" +
  "\n" +
  "Example:\n" +
  'await step("build", () => sh("cargo build"));\n' +
  'const { lines } = await step("status", () => sh("git status --short"));\n' +
  'return lines.length + " files changed";\n' +
  "\n" +
  "Refused: git commands that discard work (reset --hard, clean, restore, checkout --), " +
  "sleeping and polling loops, searches of the whole machine, removals outside the project, the " +
  "temp folder and dir or of what git holds no copy of, what the user's permission rules deny " +
  "or ask about, files that these rules forbid to read or change, programs worked out as the " +
  "command runs ($X, eval), where the user has such rules or symbol tools are on, and an " +
  "unclosed quote or bracket. If a refusal names a function or a symbol tool, go on with that. " +
  "If it asks for something literal, write it out. Every other refusal is final: do not try " +
  "another way, tell the user.";

export function workerTools(folder: string, runs: RunSettings, session: InSession) {
  const workers = new Workers(folder, runs, session);
  const beforeTool: HookCallbackMatcher = { matcher: RUN_WORKER, hooks: [workers.check] };

  const runWorker = tool(
    "run_worker",
    ABOUT_RUN,
    {
      name: z.string().describe("What the worker does, in a few words"),
      script: z.string().describe("The TypeScript script"),
    },
    (input, extra) => workers.run(input, extra),
  );

  return {
    servers: {
      [SERVER]: createSdkMcpServer({
        name: SERVER,
        alwaysLoad: true,
        timeout: LONGEST_CALL_MS,
        tools: [runWorker, runOutput(runs.folder, session.ask)],
      }),
    },
    hooks: [beforeTool],
    stop: () => workers.stop(),
  };
}
