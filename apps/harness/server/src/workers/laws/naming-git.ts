import { gitCall } from "./laws";
import { copied, has, operands, type Told } from "./reading";
import { searched } from "./searching";
import type { Plain } from "./shell";

const NO_CALL: NonNullable<ReturnType<typeof gitCall>> = { sub: "", rest: [], dir: undefined };
const OF_COMMIT = /^[^:]*:(?:[0-3]:)?(.+)$/;
const OF_LINES = /^(?:-L)?[^:]*:(.+)$/;
const MAGIC = /^:|[*?[]/;
const HERE = { text: ".", computed: false };
const UNTRACKED = /^--(?:untracked|no-index|no-exclude-standard)$/;

function compared(rest: Plain["args"]): Told[] {
  const lines = rest.flatMap(({ text, computed }, at) => {
    const isLines = text.startsWith("-L") || rest[at - 1]?.text === "-L";
    const path = isLines ? OF_LINES.exec(text)?.[1] : undefined;

    return path === undefined ? [] : [{ text: path, computed }];
  });

  return [
    { aim: "print", named: [...operands(rest), ...lines], isPathspec: true, onlyForbidden: true },
  ];
}

function shown(sub: string, rest: Plain["args"]): Told[] {
  const named = rest.flatMap(({ text, computed }) => {
    const path = OF_COMMIT.exec(text)?.[1];

    return path === undefined ? [] : [{ text: path, computed }];
  });

  return [{ aim: "print", named, isInGit: true }, ...(sub === "show" ? compared(rest) : [])];
}

function blamed(rest: Plain["args"]): Told {
  const ofLines = has(rest, /^-L/) ? { onlyForbidden: true } : {};

  return { aim: "print", named: operands(rest), ...ofLines };
}

function grepped(rest: Plain["args"]): Told[] {
  const isPathspec = !has(rest, UNTRACKED);
  const found = searched({ name: "git", args: rest }, false);
  const end = rest.findIndex(({ text }) => text === "--");
  const given = rest.slice(end + 1);

  return found.map((one) => {
    if (!isPathspec) {
      return has(one.named, MAGIC) ? { ...one, named: [HERE] } : one;
    }

    const named = end >= 0 && given.length ? given : one.named;

    return { ...one, named, isPathspec, mayBeRevision: end < 0 || !given.length };
  });
}

export function ofGit(command: Plain): Told[] {
  const { sub, rest, dir } = gitCall(command) ?? NO_CALL;
  const from = dir ? [dir] : [];
  const told = (all: Told[]) => all.map((one) => ({ ...one, from }));

  if (sub === "show" || (sub === "cat-file" && has(rest, /^(?:-p|blob)$/))) {
    return told(shown(sub, rest));
  }

  switch (sub) {
    case "blame":
    case "annotate":
      return told([blamed(rest)]);

    case "grep":
      return told(grepped(rest));

    case "diff":
      return told([
        ...(has(rest, /^\/dev\/null$/) ? [{ aim: "print" as const, named: operands(rest) }] : []),
        ...compared(rest),
      ]);

    case "log":
      return told(has(rest, /^(?:-p|-u|--patch|-L.*)$/) ? compared(rest) : []);

    case "mv":
      return told(copied("mv", rest).map((one) => ({ ...one, onlyForbidden: true })));

    case "rm":
      return told([
        { aim: "remove", named: operands(rest), isPathspec: true, onlyForbidden: true },
      ]);

    default:
      return told([]);
  }
}
