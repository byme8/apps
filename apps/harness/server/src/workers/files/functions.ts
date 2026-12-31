import { resolve } from "node:path";

import type { FileRequest } from "../types";
import { type By, changed, type Found, search, type What } from "./matching";

const LIMIT = 200;

interface FindOptions {
  limit?: number;
  ignored?: boolean;
}

type Searched = { files: string[]; indexed: string[]; forbidden: number };
type Ask = (request: FileRequest) => Promise<unknown>;

type Write = (file: string, content: string) => Promise<unknown>;

async function filesFor(ask: Ask, where: string | string[], ignored: boolean) {
  const asked = [where].flat().map((file) => ask({ do: "find", file: String(file), ignored }));
  const answers = (await Promise.all(asked)) as Searched[];
  const files = answers.flatMap((one) => one.files);
  const indexed = new Set(answers.flatMap((one) => one.indexed));
  const forbidden = answers.reduce((sum, one) => sum + one.forbidden, 0);

  if (!files.length) {
    const left = ` that the user's permission rules allow to read (${forbidden} left out)`;
    const why = forbidden ? left : "";

    throw new Error(`No file in ${[where].flat().join(", ")}${why}, so nothing was searched.`);
  }

  return { files: [...new Set(files)], indexed, forbidden };
}

function replacing(ask: Ask, write: Write, cwd: string) {
  const changing = new Map<string, Promise<unknown>>();

  async function change(file: string, what: What, by: By): Promise<number> {
    const { text, count } = changed((await ask({ do: "replace", file })) as string, what, by);

    if (!count) {
      throw new Error(`${file} does not hold ${what}, so nothing was replaced.`);
    }

    await write(file, text);

    return count;
  }

  return function replace(file: string, what: What, by: By): Promise<number> {
    const path = resolve(cwd, file);
    const before = changing.get(path) ?? Promise.resolve();
    const now = before.catch(() => {}).then(() => change(file, what, by));

    changing.set(path, now);

    return now;
  };
}

export function fileFunctions(ask: Ask, cwd: string): Record<string, unknown> {
  const write: Write = (file, content) => ask({ do: "write", file, content: String(content) });

  async function find(
    what: What,
    where: string | string[] = ".",
    { limit = LIMIT, ignored = false }: FindOptions = {},
  ): Promise<Found> {
    const { files, indexed, forbidden } = await filesFor(ask, where, ignored);
    const found = await search(what, { files, indexed, cwd, limit });

    return forbidden ? { ...found, forbidden } : found;
  }

  return {
    read: (file: string) => ask({ do: "read", file }),
    write,
    list: (where = ".", { ignored = false }: FindOptions = {}) =>
      ask({ do: "list", file: String(where), ignored }),
    find,
    replace: replacing(ask, write, cwd),
  };
}
