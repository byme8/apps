import { closeSync, openSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { APP_ROOT, androidEnv } from "./sdk";

const PROGRESS_MS = 10_000;
const SHOWN_LINES = 60;

type Warnings = Record<"ours" | "generated" | "Gradle's", string[]>;

function warningsOf(log: string): Warnings {
  const warnings: Warnings = { ours: [], generated: [], "Gradle's": [] };
  const lines = new Set(log.split("\n").map((line) => line.trim()));

  for (const line of lines) {
    if (line.startsWith("w: ")) {
      warnings[line.includes("/app/build/") ? "generated" : "ours"].push(line);
    } else if (/has been deprecated|^warning: /i.test(line)) {
      warnings["Gradle's"].push(line);
    }
  }

  return warnings;
}

function lastTask(log: string): string {
  return [...log.matchAll(/^> Task (\S+)/gm)].pop()?.[1] ?? "configuring";
}

function seconds(since: number): number {
  return Math.round((performance.now() - since) / 1000);
}

export async function gradle(...tasks: string[]): Promise<void> {
  const path = join(tmpdir(), `harness-android-gradle-${process.pid}.log`);
  const log = openSync(path, "w");
  const started = performance.now();

  console.log(`gradle ${tasks.join(" ")}, log: ${path}`);

  const child = Bun.spawn([join(APP_ROOT, "gradlew"), "--warning-mode", "all", ...tasks], {
    cwd: APP_ROOT,
    env: androidEnv(),
    stdio: ["ignore", log, log],
  });

  const ticker = setInterval(() => {
    console.log(`  +${seconds(started)}s ${lastTask(readFileSync(path, "utf8"))}`);
  }, PROGRESS_MS);

  const exit = await child.exited;

  clearInterval(ticker);
  closeSync(log);

  const text = readFileSync(path, "utf8");

  for (const [owner, lines] of Object.entries(warningsOf(text))) {
    console.log(`warnings, ${owner}: ${lines.length}`);
    lines.forEach((line) => console.log(`  ${line}`));
  }

  if (exit !== 0) {
    console.error(text.split("\n").slice(-SHOWN_LINES).join("\n"));

    throw new Error(`gradle failed (exit ${exit})`);
  }

  console.log(`gradle succeeded in ${seconds(started)}s`);
}
