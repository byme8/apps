import { type AppConfig, exePath, rootOf } from "../../../tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath("aharness"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "server/src", "server/test", "tools"],
  folderLimit: 16,
  styledDirs: ["server/src", "server/test", "tools"],
  typeCheckedDirs: ["server"],
  macSigningIdentity: process.env.A_MAC_SIGN_IDENTITY,
  exceptions: [
    {
      command: "release",
      reason:
        "packaging only; the workspace's thin-LTO release profile, never used by a dev command",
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
