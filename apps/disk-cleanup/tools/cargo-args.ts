import { type AppConfig, exePath, rootOf } from "../../Core/tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath(root, "disk_cleanup"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.NOBS_MAC_SIGN_IDENTITY,
  exceptions: [
    {
      command: "release",
      reason: "packaging only; size-tuned profile (opt-level s, fat LTO, one codegen unit, stripped), never used by a dev command",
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
        "dev-dependencies enable gpui and gpui_platform test-support, so test builds keep their own gpui build; " +
        "the dev units that build and run use are untouched",
    },
  ],
};
