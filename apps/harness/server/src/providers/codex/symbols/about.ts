import { ABOUT_PROGRAMS } from "./programs";

export const ABOUT_LIMITS =
  "How files are read and changed in this project, by you and by every sub-agent. This comes " +
  "before every other advice, earlier or later, from a mode, a skill or a tool, to look at or " +
  "change files with a shell, exec_command, apply_patch, cat, sed, rg, heredocs or scripts:\n" +
  "- Indexed source files are the Rust and TypeScript files that git tracks or does not " +
  "ignore. Look at them with outline, read, search and uses, and change them with edit. " +
  "When the user asks to see a whole one, call outline with its path and put the outline in " +
  "your answer. " +
  "apply_patch refuses them. A script for run_worker does not print or change them either.\n" +
  "- apply_patch makes new files of any kind, and changes all files that are not indexed, such " +
  "as Markdown, JSON, TOML and CSS. To change a new source file afterwards, use edit.\n" +
  "- To look at a file that is not indexed, also at the SKILL.md of a skill, use read or find " +
  "in a script for run_worker.\n" +
  "- edit and run_worker may first wait for the user's permission, which can take minutes. " +
  "When an exec cell with such a call comes back as still running, call wait on that cell " +
  "until the call has answered, and only then say what came of it or end your turn. The answer " +
  "is often there already.\n" +
  `- ${ABOUT_PROGRAMS}\n` +
  "- A refusal names the tool and the address to go on with. Do that, and do not look for a " +
  "way around it.";
