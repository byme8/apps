import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type AppConfig, type Bundled, WORKSPACE_ROOT } from "./app-config";
import { displayName, packageVersion } from "./bundle-mac";
import { npmLicenses } from "./notices-npm";

export const NOTICES_FILE = "THIRD_PARTY_NOTICES.txt";
const REPOSITORY = "the source repository";
const PHOSPHOR_LICENSE = join(WORKSPACE_ROOT, "crates", "ui-kit-gpui", "assets", "Phosphor-LICENSE.txt");
const INTER_LICENSE = join(WORKSPACE_ROOT, "crates", "ui-kit-gpui", "assets", "inter", "OFL.txt");
const SYMBOLS_LICENSE = join(WORKSPACE_ROOT, "crates", "ui-kit-gpui", "assets", "file-icons", "LICENSE");
const RULE = "=".repeat(80);

function header(config: AppConfig): string {
  return [
    `${displayName(config.root)} ${packageVersion(config.root)}`,
    "",
    "a is released under the MIT License (LICENSE in the source repository).",
    `The complete source code of this release, including the third-party code it`,
    `bundles, is available from ${REPOSITORY} at the tag of this release.`,
    "",
    "This program bundles the third-party software listed below, each under its",
    "own license. Where a component is licensed under the GNU LGPL (LAME, used for",
    "MP3 export), you may rebuild this program from that source against a modified",
    "version of the component.",
    "",
  ].join("\n");
}

function phosphor(): string {
  return [
    RULE,
    "Phosphor Icons (MIT), bundled as the icon font Phosphor.ttf",
    "",
    readFileSync(PHOSPHOR_LICENSE, "utf8").trim(),
    "",
  ].join("\n");
}

function inter(): string {
  return [
    RULE,
    "Inter (SIL Open Font License 1.1), bundled as the interface font on Windows",
    "",
    readFileSync(INTER_LICENSE, "utf8").trim(),
    "",
  ].join("\n");
}

function symbols(): string {
  return [
    RULE,
    "VS Code Symbols by Miguel Solorio (MIT), bundled as the file-type icons",
    "",
    readFileSync(SYMBOLS_LICENSE, "utf8").trim(),
    "",
  ].join("\n");
}

function crateLicenses(config: AppConfig): string {
  const dir = mkdtempSync(join(tmpdir(), "a-notices-"));
  const out = join(dir, "crates.txt");
  try {
    const run = Bun.spawnSync(
      [
        "cargo", "about", "generate", "--offline", "--fail",
        "--manifest-path", join(config.root, "Cargo.toml"),
        "-c", join(WORKSPACE_ROOT, "about.toml"),
        join(WORKSPACE_ROOT, "about.hbs"),
        "-o", out,
      ],
      { cwd: WORKSPACE_ROOT, stdout: "pipe", stderr: "pipe" },
    );
    if (run.exitCode !== 0) throw new Error(`cargo about failed:\n${run.stderr.toString().trim()}`);
    return readFileSync(out, "utf8");
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const BUNDLED: Record<Bundled, () => string> = { phosphor, inter, symbols };
const OF_THE_KIT: Bundled[] = ["phosphor", "inter", "symbols"];

function ownFile(config: AppConfig, file: string): string {
  return [RULE, readFileSync(join(config.root, file), "utf8").trim(), ""].join("\n");
}

export function noticeParts(config: AppConfig): string[] {
  const { bundled = OF_THE_KIT, npm = [], files = [], withoutText = [] } = config.notices ?? {};
  return [
    ...bundled.map((name) => BUNDLED[name]()),
    ...files.map((file) => ownFile(config, file)),
    ...npmLicenses(npm.map((folder) => join(config.root, folder)), withoutText),
  ];
}

export function writeNotices(config: AppConfig, path: string) {
  writeFileSync(path, [header(config), ...noticeParts(config), crateLicenses(config)].join("\n"));
}
