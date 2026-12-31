import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";

import { allowed, checkForbidden } from "../laws/forbidden";
import { checkWrite } from "../laws/guard";
import type { FileRequest } from "../types";
import { admit, admitFolder, type FilePlace } from "./gate";
import { filesIn, placeOf, slashed } from "./listing";

type FolderRequest = Extract<FileRequest, { do: "list" | "find" }>;

async function textOf(path: string): Promise<string> {
  const bytes = await readFile(path);

  try {
    const text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);

    if (!text.includes("\0")) {
      return text;
    }
  } catch {}

  throw new Error(`${path} is not a text file in UTF-8, so replace does not change it.`);
}

const leftOut = (count: number) =>
  `left out ${count} ${count === 1 ? "file" : "files"} ` +
  `that the user's permission rules forbid to read.`;

async function onFolder(request: FolderRequest, place: FilePlace): Promise<unknown> {
  const { cwd, policy } = place;
  const where = await placeOf(cwd, request.file);

  if (!where.only) {
    await checkForbidden("read", where.root, place);
  }

  admitFolder(request.do, where.root, place);

  const all = await filesIn(where, request.ignored, place.checkGoing);
  const files = allowed(all, policy);
  const forbidden = all.length - files.length;

  if (forbidden > 0) {
    place.note(`${request.do} in ${request.file}: ${leftOut(forbidden)}`);
  }

  await admit(request.do, files, place);

  const names = files.map((file) => slashed(relative(cwd, file)));

  if (request.do === "list") {
    return names;
  }

  const indexed = (await place.sources?.indexed(files)) ?? [];

  return { files: names, indexed: indexed.map(({ at }) => names[at]), forbidden };
}

export async function onFiles(request: FileRequest, place: FilePlace): Promise<unknown> {
  const { cwd, roots, policy } = place;
  const path = resolve(cwd, request.file);

  if (request.do === "list" || request.do === "find") {
    return onFolder(request, place);
  }

  await admit(request.do, [path], place);

  switch (request.do) {
    case "read":
      return readFile(path, "utf8");

    case "replace":
      return textOf(path);

    case "write": {
      const target = checkWrite(path, roots, policy);

      await mkdir(dirname(target), { recursive: true });
      place.checkGoing();
      await writeFile(target, request.content);

      return target;
    }

    case "remove":
      return undefined;
  }
}
