import { join } from "node:path";

import { cargo, commandArgs } from "../../../tools/app-config";
import { config } from "./cargo-args";
import { formatted } from "./formatted";

const LINK = join(config.root, "web", "src", "link");
const PARTS = join(LINK, "types");
const FILE = /^=== (\w+)$/m;

export type Written = { file: string; text: string };

type Part = { name: string; declarations: string; declared: string[] };

function printed(): string {
  if (cargo(config, commandArgs(config).build).exitCode !== 0) {
    throw new Error("the build failed");
  }

  const print = Bun.spawnSync([config.exe, "--print-types"], { stderr: "inherit" });

  if (print.exitCode !== 0) {
    throw new Error("the app did not print the types of its link");
  }

  return print.stdout.toString();
}

function partsOf(text: string): Part[] {
  const [, ...named] = text.split(FILE);
  const pairs = named.flatMap((name, at) => (at % 2 === 0 ? [[name, named[at + 1] ?? ""]] : []));

  return pairs.map(([name = "", declarations = ""]) => ({
    name,
    declarations,
    declared: [...declarations.matchAll(/^export type (\w+)/gm)].map(([, type = ""]) => type),
  }));
}

function importsOf(part: Part, parts: Part[]): string {
  const words = new Set(part.declarations.replace(/"[^"]*"/g, "").match(/\w+/g));

  return parts
    .filter((other) => other !== part)
    .flatMap(({ name, declared }) => {
      const used = declared.filter((type) => words.has(type));

      return used.length > 0 ? [`import type { ${used.join(", ")} } from "./${name}";`] : [];
    })
    .join("\n");
}

export function linkTypes(): Written[] {
  const parts = partsOf(printed()).sort((one, other) => one.name.localeCompare(other.name));
  const index = parts.map(({ name }) => `export type * from "./types/${name}";`).join("\n");

  const written = parts.map((part) => ({
    file: join(PARTS, `${part.name}.ts`),
    text: `${importsOf(part, parts)}\n\n${part.declarations}`,
  }));

  return [...written, { file: join(LINK, "types.ts"), text: index }].map(({ file, text }) => ({
    file,
    text: formatted(text, file),
  }));
}

export function leftOver(written: Written[]): string[] {
  const kept = new Set(written.map(({ file }) => file));
  const there = [...new Bun.Glob("*.ts").scanSync({ cwd: PARTS, absolute: true })];

  return there.filter((file) => !kept.has(file));
}

if (import.meta.main) {
  const written = linkTypes();

  for (const { file, text } of written) {
    await Bun.write(file, text);
  }

  for (const file of leftOver(written)) {
    await Bun.file(file).delete();
  }

  console.log(written.map(({ file }) => file).join("\n"));
}
