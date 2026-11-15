import { type AppConfig, rootOf } from "../../Core/tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: `${root}target/debug/disk_cleanup.exe`,
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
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
