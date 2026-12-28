import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

import { TARGET_DIR } from "../../../tools/app-config";
import { bundledExe, bundleIdentifier, displayName, writeBundle } from "../../../tools/bundle-mac";
import { NOTICES_FILE, writeNotices } from "../../../tools/notices";
import { config } from "./cargo-args";

const ONLY_IN_DEVELOPMENT = [
  ["--browser"],
  ["--hidden"],
  ["--live", "."],
  ["--thread", "1"],
  ["--print-types"],
];

const NEVER_KNOWN = "--stop-here";
const ORDERS = ["unknown order ", "no window ", "harness-input", "HARNESS_TEST_", "tiny_http"];
const NOT_BUNDLED = /\bgpui\b|\btiny_http\b/;

const exe = join(TARGET_DIR, "release", basename(config.exe));
const faults: string[] = [];

function check(name: string, isRight: boolean, said = ""): void {
  console.log(`${isRight ? "PASS" : "FAIL"}  ${name}${isRight ? "" : `  ${said}`}`);

  if (!isRight) {
    faults.push(name);
  }
}

function output(command: string[], env = process.env) {
  const { exitCode, stdout, stderr } = Bun.spawnSync(command, {
    cwd: config.root,
    env,
    stdin: "ignore",
    timeout: 60_000,
  });

  return { exitCode, said: `${stdout.toString()}${stderr.toString()}` };
}

function checkArguments(own: string, room: string): void {
  const env = { PATH: process.env.PATH, HOME: room, HARNESS_DATA_DIR: join(room, "data") };

  for (const words of ONLY_IN_DEVELOPMENT) {
    const { exitCode, said } = output([own, ...words, NEVER_KNOWN], env);
    const isRefused = exitCode === 2 && said.includes(`unknown argument ${words[0]}\n`);

    check(`${words.join(" ")} is unknown`, isRefused, `${exitCode}: ${said}`);
  }
}

function checkText(own: string): void {
  const bytes = readFileSync(own);
  const development = readFileSync(config.exe);

  for (const order of ORDERS.slice(0, 3)) {
    check(`"${order}" is in the development build`, development.includes(order), config.exe);
  }

  for (const order of ORDERS) {
    check(`"${order}" is not in the release`, !bytes.includes(order), own);
  }
}

function checkCrates(): void {
  const name = basename(config.exe);
  const tree = output(["cargo", "tree", "-p", name, "-e", "normal,features"]);

  check("the tree of crates can be read", tree.exitCode === 0, tree.said);
  check("no gpui and no web server among the crates", !NOT_BUNDLED.test(tree.said));
}

function plist(app: string, key: string): string {
  const file = join(app, "Contents", "Info.plist");

  return output(["plutil", "-extract", key, "raw", file]).said.trim();
}

function checkBundle(room: string): void {
  const app = join(room, `${displayName(config.root)}.app`);
  const notices = join(room, NOTICES_FILE);
  const signingIdentity = config.macSigningIdentity ?? "-";

  writeNotices(config, notices);
  writeBundle(config, { exe, app, signingIdentity, resources: [notices] });

  const signed = output(["codesign", "--verify", "--strict", "--verbose=2", app]);
  const written = output(["plutil", "-lint", join(app, "Contents", "Info.plist")]);

  check(`signed by ${signingIdentity}`, signed.exitCode === 0, signed.said);
  check("Info.plist is well formed", written.exitCode === 0, written.said);
  check("identifier", plist(app, "CFBundleIdentifier") === bundleIdentifier(config.exe));
  check("name", plist(app, "CFBundleName") === displayName(config.root));
  check("icon", plist(app, "CFBundleIconFile") === "AppIcon");

  check(
    "local sites may be shown",
    plist(app, "NSAppTransportSecurity.NSAllowsLocalNetworking") === "true",
  );

  const resources = join(app, "Contents", "Resources");
  const inside = readFileSync(join(resources, NOTICES_FILE), "utf8");

  check("notices name T3 Code", inside.includes("https://github.com/pingdotgg/t3code"));
  check("notices name the agent SDK", inside.includes("@anthropic-ai/claude-agent-sdk"));
  check("notices name no part of the kit", !/phosphor|vs code symbols|Inter \(SIL/i.test(inside));
  checkArguments(bundledExe(app, exe), room);
  checkText(bundledExe(app, exe));
}

const room = mkdtempSync(join(tmpdir(), "harness-release-check-"));

try {
  checkCrates();
  checkBundle(room);
} finally {
  rmSync(room, { recursive: true, force: true });
}

console.log(faults.length === 0 ? "the release is clean" : `${faults.length} faults`);
process.exit(faults.length === 0 ? 0 : 1);
