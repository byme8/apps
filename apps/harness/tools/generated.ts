import { config } from "./cargo-args";
import { THEME, themeCss } from "./theme-gen";
import { leftOver, linkTypes, type Written } from "./types-gen";

type Generated = { tool: string; produce: () => Written[]; extra: (made: Written[]) => string[] };

const TOOLS: Generated[] = [
  {
    tool: "theme-gen.ts",
    produce: () => [{ file: THEME, text: themeCss() }],
    extra: () => [],
  },
  { tool: "types-gen.ts", produce: linkTypes, extra: leftOver },
];

async function isFresh({ file, text }: Written): Promise<boolean> {
  const kept = Bun.file(file);

  return (await kept.exists()) && (await kept.text()) === text;
}

async function staleness({ tool, produce, extra }: Generated): Promise<string[]> {
  const named = (file: string) =>
    file.startsWith(config.root) ? file.slice(config.root.length) : file;

  try {
    const written = produce();
    const fresh = await Promise.all(written.map(isFresh));
    const stale = written.filter((_, at) => !fresh[at]).map(({ file }) => file);

    return [...stale, ...extra(written)].map(
      (file) => `${named(file)} differs from what the code gives; run: bun tools/${tool}`,
    );
  } catch (error) {
    return [`${tool}: ${error instanceof Error ? error.message : String(error)}`];
  }
}

export async function checkGenerated(): Promise<string[]> {
  const found: string[] = [];

  for (const generated of TOOLS) {
    found.push(...(await staleness(generated)));
  }

  return found;
}
