import { join } from "node:path";

const LINE = "a line of a long file, with some words and the number";
const PIECE = 1_024 * 1_024;

export const LAST_WORDS = "the end of the long file";

export async function writeLongFile(folder: string, megabytes: number): Promise<string> {
  const file = join(folder, "long.txt");
  const writer = Bun.file(file).writer();

  for (let at = 0, size = 0; size < megabytes * PIECE; at += 1) {
    const line = `${LINE} ${at}\n`;

    writer.write(line);
    size += line.length;

    if (at % 10_000 === 0) {
      await writer.flush();
    }
  }

  writer.write(`${LAST_WORDS}\n`);
  await writer.end();

  return file;
}

export function sizeOf(pid: number): number {
  const said = Bun.spawnSync(["ps", "-o", "rss=", "-p", String(pid)]).stdout.toString();

  return Math.round(Number(said) / 1_024);
}
