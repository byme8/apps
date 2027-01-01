import { homedir } from "node:os";
import { basename } from "node:path";

import { ofGit } from "./naming-git";
import {
  copied,
  copiedBlocks,
  has,
  listOf,
  type Naming,
  operands,
  PATTERN,
  RECURSIVE,
  type Told,
} from "./reading";
import { isSearch, searched } from "./searching";
import { type Called, commandFrom, executed, type Plain, scriptOf } from "./shell";
import type { Piece } from "./text/piece";
import { piecesIn } from "./text/pieces";
import { type Word, words } from "./text/words";
import { workedOut } from "./unknown";

const PRINTERS = listOf(
  "cat gcat less more nl bat head ghead tail gtail strings xxd hexdump od " +
    "base64 sort uniq cut rev tac paste column fold fmt pr " +
    "expand unexpand iconv lam look vis unvis ul uuencode b64encode zless zmore bzless view rview",
);

const STREAMS = listOf("sed gsed awk gawk mawk nawk");

const EDITORS = listOf(
  "tee gtee truncate shred patch ed ex vi vim nvim nano emacs sponge pico mg mkfile",
);

const WRITERS = listOf("sort uniq curl");
const COPIES = listOf("cp gcp install ln rsync mv gmv ditto");
const REMOVALS = listOf("rm unlink trash");

const OTHERS = listOf("diff comm join cmp jq yq wc");
const IN_PLACE = /^(?:-[a-zA-Z]*i(?:\..*)?|--in-place(?:=.*)?|-i\S*)$/;
const MOVES = /\b(?:cd|pushd|popd)\b/;
const NO_FILE = "/dev/null";
const UNKNOWN: Word = { text: "$OLDPWD", computed: true };

type Placing = { program: string; isLater?: boolean; from: Word[] };
type Folders = { own: Word[]; folder: Word[] };

function writtenInto(args: Word[]): Word[] {
  return args.flatMap(({ text, computed }, at) => {
    const joined = /^(?:-o|--output=)(.+)$/.exec(text)?.[1];

    if (joined !== undefined) {
      return [{ text: joined, computed }];
    }

    const isOutput = /^(?:-[a-zA-Z]*o|--output)$/.test(args[at - 1]?.text ?? "");

    return isOutput ? [{ text, computed }] : [];
  });
}

function changedBy({ name, args }: Plain): Told[] {
  if (!WRITERS.has(name)) {
    return [];
  }

  const named = name === "uniq" ? operands(args).slice(1, 2) : writtenInto(args);

  return named.length ? [{ aim: "change", named }] : [];
}

function toldByRest(command: Plain): Told[] {
  const { name, args } = command;

  if (REMOVALS.has(name)) {
    const isDeep = name === "trash" || has(args, RECURSIVE);

    return [{ aim: "remove", named: operands(args), isDeep }];
  }

  if (name === "diff" && args.some(({ text }) => text === NO_FILE)) {
    return [{ aim: "print", named: operands(args) }];
  }

  if (OTHERS.has(name)) {
    return [{ aim: "print", named: operands(args), onlyForbidden: true }];
  }

  if (name === "find" && has(args, /^-delete$/)) {
    const end = args.findIndex(({ text }) => text.startsWith("-"));
    const named = args.slice(0, end);

    return [{ aim: "remove", named, isDeep: true, onlyForbidden: true }];
  }

  if (name === "dd" || name === "gdd") {
    return copiedBlocks(args);
  }

  return name === "git" ? ofGit(command) : [];
}

function toldBy(command: Plain, { piped, inputs }: Piece): Told[] {
  const { name, args } = command;

  if (PRINTERS.has(name)) {
    return [{ aim: "print", named: operands(args) }, ...changedBy(command)];
  }

  if (name === "curl") {
    return changedBy(command);
  }

  if (STREAMS.has(name)) {
    const given = operands(args, /^-(?:[a-zA-Z]*[ef]|F|v)$/);
    const named = has(args, PATTERN) ? given : given.slice(1);

    return [{ aim: has(args, IN_PLACE) ? "change" : "print", named }];
  }

  if (isSearch(name)) {
    return searched(command, piped || inputs.length > 0);
  }

  if (EDITORS.has(name) || (/^(?:perl|ruby)$/.test(name) && has(args, IN_PLACE))) {
    return [{ aim: "change", named: operands(args) }];
  }

  if (COPIES.has(name)) {
    return copied(name, args);
  }

  return toldByRest(command);
}

function movedTo(all: Word[]): Word[] {
  const env = all.findIndex(({ text }) => basename(text) === "env");

  return all
    .flatMap((word, at) => {
      const joined = /^--chdir=(.+)$/.exec(word.text)?.[1];

      if (env < 0 || at < env) {
        return [];
      }

      if (joined !== undefined) {
        return [{ ...word, text: joined }];
      }

      return /^(?:-C|--chdir)$/.test(all[at - 1]?.text ?? "") && at - 1 > env ? [word] : [];
    })
    .slice(0, 1);
}

function enteredBy({ name, args }: Plain): Word | undefined {
  if (name === "popd") {
    return UNKNOWN;
  }

  if (name !== "cd" && name !== "pushd") {
    return undefined;
  }

  const [to] = operands(args);

  if (!to) {
    return name === "cd" ? { text: homedir(), computed: false } : UNKNOWN;
  }

  return to.text === "-" ? UNKNOWN : to;
}

const redirected = (targets: Word[]) => targets.filter(({ text }) => text);

function placed(told: Told[], { program, isLater = false, from }: Placing): Naming[] {
  return told.map((one) => ({ program, isLater, ...one, from: [...from, ...(one.from ?? [])] }));
}

function run(command: Called, piece: Piece, { own, folder }: Folders): Naming[] {
  const { name: program, isLater } = command;
  const told = toldBy(command, piece);
  const isPrinted = told.some(({ aim, onlyForbidden }) => aim === "print" && !onlyForbidden);
  const inputs: Told = { aim: "print", named: redirected(piece.inputs) };
  const script = scriptOf(command);

  const inner = executed(command).flatMap((one) =>
    run({ ...one, isLater: true }, piece, { own, folder }),
  );

  const scripted = (script ? namingsIn(script, own) : []).map((one) =>
    isLater && one.named.length ? { ...one, isLater } : one,
  );

  const unknown = workedOut(command);
  const hidden: Told[] = unknown === undefined ? [] : [{ aim: "print", named: [], unknown }];

  return [
    ...placed(hidden, { program, from: own }),
    ...placed(told, { program, isLater, from: own }),
    ...placed([isPrinted ? inputs : { ...inputs, onlyForbidden: true }], { program, from: folder }),
    ...scripted,
    ...inner,
  ];
}

export function namingsIn(source: string, from: Word[] = []): Naming[] {
  const found: Naming[] = [];
  const folders = new Map<number, Word[]>([[0, from]]);

  for (const piece of piecesIn(source)) {
    const all = words(piece.text);
    const command = commandFrom(all);
    const program = command?.name ?? "<";
    const scope = [0, ...piece.scope];
    const folder = folders.get(scope.findLast((one) => folders.has(one))!)!;
    const own = [...folder, ...movedTo(all.slice(0, all.length - (command?.args.length ?? 0)))];

    const outputs: Told = { aim: "change", named: redirected(piece.outputs) };
    const inputs: Told = { aim: "print", named: redirected(piece.inputs) };

    found.push(...placed([outputs], { program, from: folder }));

    if (!command) {
      found.push(...placed([inputs], { program, from: own }));
      continue;
    }

    const entered = enteredBy(command);

    if (entered) {
      folders.set(scope.at(-1)!, [...folder, entered]);
      continue;
    }

    found.push(...run(command, piece, { own, folder }));

    if (command.name === "eval" && MOVES.test(scriptOf(command) ?? "")) {
      folders.set(scope.at(-1)!, [...folder, UNKNOWN]);
    }
  }

  return found;
}
