import { type AppConfig, exePath, rootOf } from "../../../tools/app-config";

const root = rootOf(import.meta.url);
const GUI_BIN_ONLY = ["--bin", "agit"];
const WINDOWS = process.platform === "win32";

export const config: AppConfig = {
  root,
  exe: exePath("agit"),
  profileArgs: WINDOWS ? GUI_BIN_ONLY : [],
  featureArgs: WINDOWS ? [] : GUI_BIN_ONLY,
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.A_MAC_SIGN_IDENTITY,
  windowsConsoleBin: "agit-cli",
  exceptions: [
    {
      command: "release",
      reason: "packaging only; the workspace's thin-LTO release profile, never used by a dev command",
    },
    {
      command: "lint",
      reason:
        "cargo compiles clippy's own check-mode units and cannot reuse build output; " +
        "build-check proves they stay fresh and never invalidate the build's units",
    },
    {
      command: "test",
      reason:
        "test builds enable gpui test-support and keep their own gpui build, " +
        "which does not touch the dev units that build and run use",
    },
  ],
};
