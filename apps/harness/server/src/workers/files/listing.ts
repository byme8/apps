import { execFile } from "node:child_process";
import { lstat, readdir, stat } from "node:fs/promises";
import { join, relative, resolve, sep } from "node:path";

const MOST_FILES = 20_000;
const MOST_SEEN = 200_000;
const MOST_WILDCARDS = 12;
const LEFT_OUT = new Set(["node_modules", "target"]);
const MAGIC = /[*?{]/;
const GIT_BYTES = 256 * 1024 * 1024;

export interface Place {
  root: string;
  only?: RegExp;
}

interface Walk {
  files?: string[];
  most?: number;
  checkGoing?: () => void;
}

export const slashed = (path: string) => (sep === "/" ? path : path.replaceAll(sep, "/"));

const isItself = (name: string) => /^\.\/?$/.test(name);

const kindOf = (path: string) => stat(path).catch(() => undefined);

function expression(pattern: string): RegExp {
  let depth = 0;

  if ((pattern.match(/\*+|\?/g)?.length ?? 0) > MOST_WILDCARDS) {
    throw new Error(`${pattern} has more than ${MOST_WILDCARDS} wildcards.`);
  }

  const body = pattern.replace(/\*\*\/|\*\*|[*?{},.+^$()|[\]\\]/g, (found) => {
    switch (found) {
      case "**/":
        return "(?:[^/]+/)*";
      case "**":
        return ".*";
      case "*":
        return "[^/]*";
      case "?":
        return "[^/]";
      case "{":
        depth++;

        return "(?:";
      case "}":
        return depth-- > 0 ? ")" : "\\}";
      case ",":
        return depth > 0 ? "|" : ",";
      default:
        return `\\${found}`;
    }
  });

  if (depth !== 0) {
    throw new Error(`The braces in ${pattern} do not match.`);
  }

  return new RegExp(`^${body}$`);
}

export async function placeOf(cwd: string, where: string): Promise<Place> {
  const path = resolve(cwd, where);

  if (await kindOf(path)) {
    return { root: path };
  }

  const parts = slashed(where).split("/");
  const magic = parts.findIndex((part) => MAGIC.test(part));
  const top = parts[0] === "" ? "/" : ".";
  const fixed = magic < 0 ? where : parts.slice(0, magic).join("/") || top;
  const root = resolve(cwd, fixed);

  if (magic < 0 || !(await kindOf(root))?.isDirectory()) {
    throw new Error(`There is no ${root}.`);
  }

  return { root, only: expression(parts.slice(magic).join("/")) };
}

function git(root: string, ...args: string[]): Promise<{ code: number; text: string }> {
  return new Promise((done) => {
    execFile(
      "git",
      ["-C", root, ...args],
      { maxBuffer: GIT_BYTES, windowsHide: true },
      (error, text) => done({ code: error ? Number(error.code) || 1 : 0, text }),
    );
  });
}

export async function listed(root: string, specs: string[]): Promise<string[]> {
  const { code, text } = await git(root, "ls-files", "-z", "--cached", "--", ...specs);

  const names = code ? [] : text.split("\0").filter(Boolean);

  return names.map((name) => join(root, name));
}

function checkSeen(files: string[], root: string, most = MOST_SEEN): void {
  if (files.length > most) {
    const seen = MOST_SEEN.toLocaleString("en-US");

    throw new Error(`${root} holds over ${seen} files. Name a folder in it.`);
  }
}

export async function walked(
  root: string,
  all: boolean,
  { files = [], most = MOST_SEEN, checkGoing }: Walk = {},
): Promise<string[]> {
  checkGoing?.();

  for (const entry of await readdir(root, { withFileTypes: true }).catch(() => [])) {
    const path = join(root, entry.name);

    if (entry.isDirectory()) {
      if (entry.name !== ".git" && (all || !LEFT_OUT.has(entry.name))) {
        await walked(path, all, { files, most, ...(checkGoing ? { checkGoing } : {}) });
      }
    } else if (entry.isFile() || (await kindOf(path))?.isFile()) {
      files.push(path);
    }
  }

  checkSeen(files, root, most);

  return files;
}

export async function filesUnder(
  root: string,
  ignored: boolean,
  checkGoing: () => void = () => {},
): Promise<string[]> {
  checkGoing();

  if (ignored || (await git(root, "check-ignore", "-q", root)).code === 0) {
    return walked(root, ignored, { checkGoing });
  }

  const known = await git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard");

  if (known.code !== 0) {
    return walked(root, false, { checkGoing });
  }

  const names = [...new Set(known.text.split("\0").filter(Boolean))];

  checkSeen(names, root);

  const found = await Promise.all(
    names.map(async (name) => {
      const path = join(root, name);
      const kind = await lstat(path).catch(() => undefined);

      if (kind?.isDirectory()) {
        if (isItself(name)) {
          return walked(root, false, { checkGoing });
        }

        return filesUnder(path, false, checkGoing);
      }

      return kind?.isFile() || (kind && (await kindOf(path))?.isFile()) ? [path] : [];
    }),
  );

  return found.flat();
}

export async function filesIn(
  { root, only }: Place,
  ignored: boolean,
  checkGoing?: () => void,
): Promise<string[]> {
  if (!(await kindOf(root))?.isDirectory()) {
    return [root];
  }

  const files = (await filesUnder(root, ignored, checkGoing)).filter(
    (path) => !only || only.test(slashed(relative(root, path))),
  );

  if (files.length > MOST_FILES) {
    throw new Error(
      `${files.length.toLocaleString("en-US")} files in ${root}; ` +
        `at most ${MOST_FILES.toLocaleString("en-US")} are looked at. ` +
        `Name a folder or a pattern such as src/**/*.md.`,
    );
  }

  return files.sort();
}
