import { mkdtemp, rm, writeFile } from "node:fs/promises";
import * as modules from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

export class ScriptError extends Error {
  override name = "ScriptError";

  constructor(
    readonly problem: string,
    readonly line?: number,
  ) {
    super(problem);
  }
}

export interface Stripped {
  code: string;
  lines?: number[];
}

interface BuildLog {
  message: string;
  position?: { line: number } | null;
}

interface Built {
  success: boolean;
  logs: BuildLog[];
  outputs: { kind: string; text: () => Promise<string> }[];
}

interface BunRuntime {
  build: (options: Record<string, unknown>) => Promise<Built>;
}

const bun = (globalThis as { Bun?: BunRuntime }).Bun;
const NEEDS = "Workers need Bun, or Node 22.13, 23.2 or newer.";

function linesOf(code: string, map: string): number[] {
  const source = new modules.SourceMap(JSON.parse(map) as modules.SourceMapPayload);
  let last = 1;

  return code.split("\n").map((text, index) => {
    const entry = source.findEntry(index, Math.max(text.search(/\S/), 0));

    if ("originalLine" in entry) {
      last = entry.originalLine + 1;
    }

    return last;
  });
}

async function withBun(runtime: BunRuntime, source: string): Promise<Stripped> {
  const folder = await mkdtemp(join(tmpdir(), "harness-worker-"));

  try {
    const file = join(folder, "worker.ts");

    await writeFile(file, source);

    const built = await runtime.build({
      entrypoints: [file],
      target: "bun",
      format: "esm",
      external: ["*"],
      sourcemap: "external",
      throw: false,
    });

    if (!built.success) {
      const log = built.logs[0];

      throw new ScriptError(log?.message ?? "Bun could not read the script", log?.position?.line);
    }

    const textOf = (kind: string) =>
      built.outputs.find((output) => output.kind === kind)?.text() ?? Promise.resolve("");

    const [code, map] = await Promise.all([textOf("entry-point"), textOf("sourcemap")]);

    return { code, lines: linesOf(code, map) };
  } finally {
    await rm(folder, { recursive: true, force: true });
  }
}

function nodeProblem(error: Error): ScriptError {
  const line = /,-\[(\d+):/.exec(error.message) ?? /^[^\n]*:(\d+)\n/.exec(error.stack ?? "");
  const said = error.message.trim().split("\n")[0] ?? "";

  return new ScriptError(said.replace(/^x\s+/, ""), line ? Number(line[1]) : undefined);
}

export async function strip(source: string): Promise<Stripped> {
  if (bun) {
    return withBun(bun, source);
  }

  if (typeof modules.stripTypeScriptTypes !== "function") {
    throw new ScriptError(`${NEEDS} This is Node ${process.versions.node}.`);
  }

  try {
    return { code: modules.stripTypeScriptTypes(source) };
  } catch (error) {
    throw nodeProblem(error as Error);
  }
}
