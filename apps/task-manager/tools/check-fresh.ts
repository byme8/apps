import { readdirSync, statSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { ROOT, cargo } from "./cargo-args";
import { BUILD_STEP_ARGS, LINT_ARGS, TEST_ARGS } from "./dev";

type Unit = { package: string; target: string; test: boolean; fresh: boolean };
type StepResult = { ok: boolean; units: Unit[]; stderr: string };

function withJson(args: string[]): string[] {
  const split = args.indexOf("--");
  const head = split < 0 ? args : args.slice(0, split);
  const tail = split < 0 ? [] : args.slice(split);
  return [...head, "--message-format=json", ...tail];
}

function step(args: string[]): StepResult {
  const result = cargo(withJson(args), false);
  const units: Unit[] = [];
  for (const line of result.stdout.toString().split("\n")) {
    if (!line.startsWith("{")) continue;
    const message = JSON.parse(line);
    if (message.reason !== "compiler-artifact") continue;
    units.push({
      package: message.package_id,
      target: message.target.name,
      test: message.profile.test,
      fresh: message.fresh,
    });
  }
  return { ok: result.exitCode === 0, units, stderr: result.stderr.toString() };
}

function describe(unit: Unit): string {
  return `${unit.target}${unit.test ? " (test)" : ""} [${unit.package}]`;
}

function rebuilt(result: StepResult, allowed: (unit: Unit) => boolean = () => false): string[] {
  return result.units.filter((unit) => !unit.fresh && !allowed(unit)).map(describe);
}

export function checkFreshness(): string[] {
  const failures: string[] = [];
  const first = step(BUILD_STEP_ARGS);
  if (!first.ok) return [`build failed:\n${first.stderr}`];

  const testBuild = [...TEST_ARGS, "--no-run"];
  const commands: [string, string[], (unit: Unit) => boolean][] = [
    ["test (own units may compile)", testBuild, () => true],
    ["test (second run)", testBuild, () => false],
    ["run", BUILD_STEP_ARGS, () => false],
    ["shot", BUILD_STEP_ARGS, () => false],
    ["lint", LINT_ARGS, () => false],
    ["build (after test and lint)", BUILD_STEP_ARGS, () => false],
  ];
  for (const [name, args, allowed] of commands) {
    const result = step(args);
    if (!result.ok) {
      failures.push(`${name}: build step failed:\n${result.stderr}`);
      continue;
    }
    for (const unit of rebuilt(result, allowed)) failures.push(`${name} rebuilt ${unit}`);
  }
  return failures;
}

function markdownFiles(dir: string): string[] {
  const found: string[] = [];
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "target" || entry.name.startsWith(".")) continue;
    const path = join(dir, entry.name);
    if (entry.isDirectory()) found.push(...markdownFiles(path));
    else if (entry.name.endsWith(".md")) found.push(path);
  }
  return found;
}

export function checkDocsInvalidation(): string[] {
  const touched = markdownFiles(ROOT);
  if (touched.length === 0) return ["no documentation or ledger files to touch"];
  const saved = touched.map((path) => ({ path, stat: statSync(path) }));
  const now = new Date();
  try {
    for (const { path } of saved) utimesSync(path, now, now);
    const result = step(BUILD_STEP_ARGS);
    if (!result.ok) return [`build failed:\n${result.stderr}`];
    return rebuilt(result).map((unit) => `touching ${touched.length} .md files rebuilt ${unit}`);
  } finally {
    for (const { path, stat } of saved) utimesSync(path, stat.atime, stat.mtime);
  }
}
