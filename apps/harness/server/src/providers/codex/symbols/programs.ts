export const CLOSED_PROGRAMS = ["node_repl", "cua_repl"];

export const ABOUT_PROGRAMS =
  "The tools of node_repl and cua_repl are closed here: they run any JavaScript, so they are a " +
  "shell by another name.";

export const PROGRAM_REFUSED =
  `${ABOUT_PROGRAMS} Use run_worker for commands and for files that are not indexed, and ` +
  "outline, read, search, uses and edit for source files. If the task needs these tools " +
  "themselves, for example to use an app on this computer, tell the user: they come back when " +
  "Symbol tools are switched off for this folder and the conversation is opened again.";
