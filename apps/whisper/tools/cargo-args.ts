import { type AppConfig, exePath, rootOf } from "../../Core/tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath(root, "nobs_whisper"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.NOBS_MAC_SIGN_IDENTITY,
  macMenuBarAgent: true,
  exceptions: [
    {
      command: "release",
      reason: "packaging only; LLVM thin-LTO release profile, never used by a dev command",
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
        "test builds enable gpui test-support and keep their own gpui build; " +
        "[profile.test] codegen-backend = \"llvm\" makes test units unwind panics (Cranelift cannot on Windows) " +
        "and does not touch the dev units that build and run use",
    },
  ],
};
