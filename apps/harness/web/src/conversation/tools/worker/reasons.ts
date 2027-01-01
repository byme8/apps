const TAG = /^\[RULE-[\w-]+\] /;
const ONE = "(.+?) is an indexed source file";
const FOLDER = "it holds (\\d+) indexed source files?, such as (.+?)";
const STOPPED = "so it was not (printed|changed|removed) and the run was stopped\\.";
const HALTED = new RegExp(`^(?:${ONE}|${FOLDER}), ${STOPPED}`);

const DONE: Record<string, string> = { printed: "read", changed: "changed", removed: "removed" };

const HOW: Record<string, string> = {
  printed: "The agent has to read source files with the symbol tools.",
  changed: "The agent has to change source files with the symbol tools.",
  removed: "Outside the folder it works in, the agent has to remove or move source files with git.",
};

export type Words = { words: string; forAgent: string | null };

export function wordsFor(reason: string): Words {
  const text = reason.replace(TAG, "");
  const [, file, count, example, deed = ""] = HALTED.exec(text) ?? [];

  if (file === undefined && count === undefined) {
    return { words: text, forAgent: null };
  }

  const end = `was not ${DONE[deed]}, and the run was stopped.`;

  if (file !== undefined) {
    return { words: `${file} ${end} ${HOW[deed]}`, forAgent: text };
  }

  const held = `${count} source ${count === "1" ? "file" : "files"}, such as ${example}`;

  return { words: `The folder ${end} It holds ${held}. ${HOW[deed]}`, forAgent: text };
}
