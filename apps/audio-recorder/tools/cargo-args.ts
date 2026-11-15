import { type AppConfig, rootOf } from "../../Core/tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: `${root}target/debug/audio-recorder.exe`,
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  exceptions: [
    {
      command: "release",
      reason: "packaging only; never used by a dev command",
    },
  ],
};
