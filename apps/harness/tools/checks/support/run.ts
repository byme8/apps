import { join } from "node:path";

import { chromium, webkit } from "../../../web/node_modules/@playwright/test";
import { cargo, commandArgs } from "../../../../../tools/app-config";
import { config } from "../../cargo-args";
import { type Check, shortened } from "./cases";

const CHECKS = join(config.root, "tools", "checks");
const NOT_CHECKS = /^(support\/|app\.ts$|stub\.ts$|words\.ts$)/;
const ONLY_WHEN_NAMED = ["measure"];

function known(): string[] {
  const files = [...new Bun.Glob("**/*.ts").scanSync(CHECKS)].map((file) => {
    return file.replaceAll("\\", "/");
  });

  return files
    .filter((file) => !NOT_CHECKS.test(file))
    .map((file) => file.replace(/\.ts$/, ""))
    .sort();
}

export function named(name: string, checks: string[]): string | { problem: string } {
  const found = checks.filter((check) => check === name || check.endsWith(`/${name}`));
  const isWhole = found.includes(name);
  const [one] = isWhole ? [name] : found;

  if (one === undefined) {
    return { problem: `no check named ${name}; checks: ${checks.join(", ")}` };
  }

  if (found.length > 1 && !isWhole) {
    return { problem: `${name} can be ${found.join(" or ")}` };
  }

  return one;
}

export async function faultsOf(name: string, onlyWebKit = false): Promise<string[]> {
  const file = named(name, known());

  if (typeof file !== "string") {
    return [file.problem];
  }

  const { check, engines = [webkit, chromium] } = (await import(
    join(CHECKS, `${file}.ts`)
  )) as Check;

  const faults: string[] = [];

  for (const engine of onlyWebKit ? [webkit] : engines) {
    const browser = await engine.launch();

    try {
      const found = await check(browser).catch((error: unknown) => [shortened(error)]);

      faults.push(...found.map((fault) => `${engine.name()}, ${fault}`));
    } finally {
      await browser.close();
    }
  }

  return faults;
}

export async function runChecks(args: string[]): Promise<number> {
  const all = known();
  const names = args.filter((arg) => arg !== "--webkit").map((name) => named(name, all));
  const problems = names.filter((name) => typeof name !== "string");
  const wanted = names.filter((name) => typeof name === "string");

  if (problems.length > 0) {
    problems.forEach(({ problem }) => console.error(problem));

    return 2;
  }

  const built = cargo(config, commandArgs(config).snapshot);

  if (built.exitCode !== 0) {
    return built.exitCode ?? 1;
  }

  const usual = all.filter((name) => !ONLY_WHEN_NAMED.includes(name));
  let result = 0;

  for (const name of wanted.length > 0 ? wanted : usual) {
    const faults = await faultsOf(name, args.includes("--webkit"));

    console.log(faults.length === 0 ? `ok    ${name}` : `FAIL  ${name}`);
    faults.forEach((fault) => console.log(`      ${fault}`));
    result = faults.length > 0 ? 1 : result;
  }

  return result;
}
