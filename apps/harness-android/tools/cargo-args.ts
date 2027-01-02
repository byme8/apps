import { join } from "node:path";

import { type AppConfig, WORKSPACE_ROOT, exePath, rootOf } from "../../../tools/app-config";

export const config: AppConfig = {
  root: rootOf(import.meta.url),
  cargoRoot: join(WORKSPACE_ROOT, "crates", "harness-remote-ffi"),
  exe: exePath("harness-remote-ffi"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: [
    "tools",
    "app/src",
    "../../packages/ui-kit-compose/src",
    "../../crates/harness-remote-ffi/src",
  ],
  folderLimit: 16,
  styledDirs: ["tools"],
  exceptions: [
    {
      command: "lint",
      reason:
        "cargo compiles clippy's own check-mode units and cannot reuse build output; " +
        "build-check proves they stay fresh and never invalidate the build's units",
    },
    {
      command: "the app's build",
      reason:
        "it goes to target/android with a Rust of its own, as Homebrew's has no Android target",
    },
  ],
};
