import { type AppConfig, exePath, rootOf } from "../../../tools/app-config";

const root = rootOf(import.meta.url);
const PACKAGES = "../../packages";
const KIT_DIRS = [`${PACKAGES}/ui-kit-web/src`, `${PACKAGES}/ui-kit-gallery/src`];

export const config: AppConfig = {
  root,
  exe: exePath("aharness"),
  profileArgs: [],
  featureArgs: [],
  commandFeatures: { test: ["browser"], lint: ["browser"], snapshot: ["browser"] },
  env: {},
  sourceDirs: ["src", "server/src", "server/test", "tools", "web/src", "web/test", ...KIT_DIRS],
  folderLimit: 16,
  styledDirs: ["server/src", "server/test", "tools", "web/src", "web/test", ...KIT_DIRS],
  typeCheckedDirs: ["server", "web", `${PACKAGES}/ui-kit-gallery`],
  macSigningIdentity: process.env.A_MAC_SIGN_IDENTITY,
  macAllowsLocalNetworking: true,
  mustBeClosed: true,
  notices: {
    bundled: [],
    npm: ["server", "web"],
    files: ["web/NOTICE"],
    withoutText: ["lru_map", "standardwebhooks"],
  },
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
        "the feature `browser` is on so that the carrier used by the pictures is built and " +
        "tested; it changes this crate only, whose test units are its own anyway",
    },
    {
      command: "snapshot",
      reason:
        "pictures are taken through the feature `browser`, which `build` and `run` never have",
    },
  ],
};
