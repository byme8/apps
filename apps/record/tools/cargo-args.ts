import { type AppConfig, exePath, rootOf } from "../../../tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath("arecord"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.A_MAC_SIGN_IDENTITY,
  exceptions: [
    {
      command: "release",
      reason: "packaging only; never used by a dev command",
    },
  ],
};
