import { type AppConfig, exePath, rootOf } from "../../Core/tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath(root, "audio-recorder"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.NOBS_MAC_SIGN_IDENTITY,
  exceptions: [
    {
      command: "release",
      reason: "packaging only; never used by a dev command",
    },
  ],
};
