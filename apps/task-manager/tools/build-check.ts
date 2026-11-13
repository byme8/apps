import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { EXCEPTIONS, ROOT, cargo } from "./cargo-args";
import { checkDocsInvalidation, checkFreshness } from "./check-fresh";
import { LINT_ARGS } from "./dev";

const LINE_LIMIT = 256;
const SOURCE_DIRS = ["src", "tools"];
const SOURCE_EXTENSIONS = [".rs", ".ts", ".wgsl", ".hlsl"];

type Part = { name: string; failures: string[]; summary?: string };

function sourceFiles(dir: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) found.push(...sourceFiles(path));
    else if (SOURCE_EXTENSIONS.some((ext) => entry.name.endsWith(ext))) found.push(path);
  }
  return found;
}

function checkLines(): string[] {
  const files = SOURCE_DIRS.flatMap((dir) => sourceFiles(join(ROOT, dir)));
  return files.flatMap((file) => {
    const lines = readFileSync(file, "utf8").split("\n").length - 1;
    return lines > LINE_LIMIT ? [`${file.slice(ROOT.length)}: ${lines} lines (limit ${LINE_LIMIT})`] : [];
  });
}

function checkCommand(args: string[]): string[] {
  const result = cargo(args, false);
  if (result.exitCode === 0) return [];
  return [`cargo ${args.join(" ")} failed:\n${result.stdout.toString()}${result.stderr.toString()}`];
}

const parts: Part[] = [];
const run = (name: string, check: () => string[]) => parts.push({ name, failures: check() });

run("line limit", checkLines);
run("format", () => checkCommand(["fmt", "--check"]));
run("lint", () => checkCommand(LINT_ARGS));
run("one build", checkFreshness);
run("docs do not invalidate", checkDocsInvalidation);

console.log("exceptions to the shared build arguments:");
for (const exception of EXCEPTIONS) console.log(`  ${exception.command}: ${exception.reason}`);
console.log();
for (const part of parts) {
  const verdict = part.failures.length === 0 ? "PASS" : "FAIL";
  console.log(`${verdict}  ${part.name}${part.summary ? `  (${part.summary})` : ""}`);
  for (const failure of part.failures) console.log(`      ${failure.replaceAll("\n", "\n      ")}`);
}
process.exit(parts.every((part) => part.failures.length === 0) ? 0 : 1);
