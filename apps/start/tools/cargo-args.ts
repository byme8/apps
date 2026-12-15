import { type AppConfig, exePath, rootOf } from "../../../tools/app-config";

const root = rootOf(import.meta.url);

export const config: AppConfig = {
  root,
  exe: exePath("start"),
  profileArgs: [],
  featureArgs: [],
  env: {},
  sourceDirs: ["src", "tools"],
  macSigningIdentity: process.env.NOBS_MAC_SIGN_IDENTITY,
  macUsageDescriptions: {
    NSBluetoothAlwaysUsageDescription: "NoBS Start lists your Bluetooth audio devices so you can connect them.",
    NSCameraUsageDescription: "NoBS Start shows your camera picture so you can check it and take a photo.",
    NSMicrophoneUsageDescription: "NoBS Start shows your microphone level and records a short test you can play back.",
  },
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
