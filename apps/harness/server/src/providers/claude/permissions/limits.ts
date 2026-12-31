import type { HookCallback } from "@anthropic-ai/claude-agent-sdk";

import type { Ask } from "../../../protocol";
import { beforeFileTool } from "./indexed";

export const ABOUT_LIMITS =
  "How files are read and changed in this project. This comes before every other advice, " +
  "earlier or later, from a mode, a skill, an agent's description or a tool, to look at or " +
  "change files with Bash, cat, sed, grep, heredocs or scripts, or with Read and Edit:\n" +
  "- Indexed source files are the Rust and TypeScript files that git tracks or does not " +
  "ignore. Read, Edit, NotebookEdit and Write refuse them. Look at them with outline, read, " +
  "search and uses, and change them with edit. A script for run_worker does not print or " +
  "change them either.\n" +
  "- Write may make a new file of any kind. To change it afterwards, use edit if it is " +
  "indexed.\n" +
  "- There is no Grep. search and uses take its place for source; for other files use find in " +
  "a script for run_worker.\n" +
  "- All other files, such as Markdown, JSON, TOML and CSS, are read and changed with Read, " +
  "Edit and Write as usual.\n" +
  "- A refusal names the tool and the address to go on with. Do that, and do not look for a " +
  "way around it.\n" +
  "- An agent that has a worktree of its own works at the root of the worktree: its paths " +
  "start there, not in the folder of the agent that started it, and it uses the files of the " +
  "worktree only.";

export function limitsFor(ask: Ask, session: string, about: string[]) {
  const tell: HookCallback = async () => ({
    hookSpecificOutput: {
      hookEventName: "SubagentStart",
      additionalContext: about.join("\n\n"),
    },
  });

  return {
    takenAway: ["Grep"],
    hooks: { PreToolUse: [beforeFileTool(ask, session)], SubagentStart: [{ hooks: [tell] }] },
  };
}
