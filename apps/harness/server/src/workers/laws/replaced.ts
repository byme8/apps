import { readsCode } from "./code";
import { commandFrom, executed, type Plain, refuse, scriptOf } from "./shell";
import { HERE, type Piece } from "./text/piece";
import { piecesIn } from "./text/pieces";
import { words } from "./text/words";

const RULE = "RULE-worker-functions";
const PRINTERS = new Set(["cat", "echo", "printf", ":"]);
const OUTPUT = "sh gives the whole output as text and lines";

const EDITS = {
  file:
    "replace(file, what, by) changes text in a file, " +
    "find(what, where) gives the lines that match, read(file) gives the whole text",
  pipe: `pick or change the text in the script: ${OUTPUT}`,
};

const READS = {
  file: "read(file) gives the text of a file",
  pipe: `leave it out: ${OUTPUT}`,
};

const ENDS = {
  file:
    "read(file) gives the text of a file, " +
    'and (await read(file)).split("\\n").slice(-20) its last lines',
  pipe:
    "leave it out: the report already shows the end of a failed command's output, " +
    "and in the script sh gives all of it, so lines.slice(-20) or lines.slice(0, 20) picks a part",
};

const RECORDED =
  "leave it out: the output of every command is recorded anyway, and sh gives it as text. " +
  "To write a file, use write(file, content)";

const INSTEAD: [string, { file: string; pipe: string }][] = [
  ["sed gsed awk gawk mawk nawk", EDITS],
  ["cat gcat less more nl bat", READS],
  ["head ghead tail gtail", ENDS],
  ["tee gtee", { file: RECORDED, pipe: RECORDED }],
];

const REPLACED = new Map(
  INSTEAD.flatMap(([names, texts]) => names.split(" ").map((name) => [name, texts] as const)),
);

const CODE =
  "write the code in the script itself, " +
  'or put it into a file with write(path.join(dir, "name"), code) and run that file';

const HEREDOC =
  "a heredoc is not needed: write(path.join(dir, name), text) makes a file, " +
  "and the command takes its path (git commit -F <file>)";

function checkOutputs({ outputs, heredoc }: Piece, command?: Plain): void {
  const [target] = outputs;

  if (target === undefined) {
    return;
  }

  if (!command || heredoc || PRINTERS.has(command.name)) {
    refuse(RULE, `> ${target.text}: write(file, content) writes a file.`);
  }

  refuse(
    RULE,
    `> ${target.text}: ${RECORDED}. ` +
      `For a file that is not text, use the program's own option for its output file.`,
  );
}

const prints = (text: string) => PRINTERS.has(commandFrom(words(text))?.name ?? "");

function groupBefore({ before, scope }: Piece, earlier: Piece[]): Piece[] {
  if (!before.trim()) {
    const start = earlier.findLastIndex((piece) => piece.scope.length <= scope.length);

    return earlier.slice(start + 1);
  }

  if (!/^\s*\}/.test(before)) {
    return [];
  }

  let depth = 0;

  const start = earlier.findLastIndex(({ text }) => {
    depth += Number(/^\s*\}/.test(text)) - Number(/^\s*(?:\w+\s+)*\{\s/.test(text));

    return depth === 0;
  });

  return earlier.slice(Math.max(start, 0));
}

function checkInput(piece: Piece, command: Plain, earlier: Piece[]): void {
  const { heredoc, herestring, piped, before } = piece;
  const isFed = prints(before) || groupBefore(piece, earlier).some(({ text }) => prints(text));
  const printed = piped && isFed;
  const given = heredoc || herestring || printed;

  const here = command.args.findIndex(({ text }) => text === HERE);
  const args = here < 0 ? command.args : command.args.slice(0, here);

  if (given && readsCode(command.name, args) === "input") {
    refuse(RULE, `code for ${command.name} on the command line: ${CODE}.`);
  }
}

function checkProgram(command: Plain, piped: boolean): void {
  const instead = REPLACED.get(command.name);

  if (instead) {
    refuse(RULE, `${command.name}: ${piped ? instead.pipe : instead.file}.`);
  }

  if (readsCode(command.name, command.args) === "argument") {
    refuse(RULE, `code for ${command.name} on the command line: ${CODE}.`);
  }

  const script = scriptOf(command);

  if (script) {
    checkReplaced(script);
  }

  executed(command).forEach((inner) => checkProgram(inner, false));
}

export function checkReplaced(source: string): void {
  const pieces = piecesIn(source);

  for (const [at, piece] of pieces.entries()) {
    const command = commandFrom(words(piece.text));

    checkOutputs(piece, command);

    if (piece.inputs.length && !piece.text.trim()) {
      refuse(RULE, `$(<file): ${READS.file}.`);
    }

    if (command) {
      checkInput(piece, command, pieces.slice(0, at));
      checkProgram(command, piece.piped && !command.isLater);
    }

    if (piece.heredoc) {
      refuse(RULE, `${HEREDOC}.`);
    }
  }
}
