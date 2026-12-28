import { expect, test } from "bun:test";
import { infoPlist } from "./bundle-mac";
import { splitShotArgs } from "./dev";

// TEST_POINT: without `--` nothing may reach the app, or the app would receive shot.ts flags.
test("no separator gives shot args only", () => {
  expect(splitShotArgs(["--out", "a.png"])).toEqual({ shotArgs: ["--out", "a.png"], appArgs: [] });
});

// TEST_POINT: args before `--` go to shot.ts and args after go to the app, split at the first separator.
test("separator splits shot args from app args", () => {
  expect(splitShotArgs(["--out", "a.png", "--", "--scan", "x"])).toEqual({
    shotArgs: ["--out", "a.png"],
    appArgs: ["--scan", "x"],
  });
});

// TEST_POINT: a leading `--` means shot.ts gets no args of its own and everything goes to the app.
test("leading separator passes everything to the app", () => {
  expect(splitShotArgs(["--", "a"])).toEqual({ shotArgs: [], appArgs: ["a"] });
});

// TEST_POINT: a trailing `--` is valid and yields no app args instead of throwing.
test("trailing separator gives empty app args", () => {
  expect(splitShotArgs(["x", "--"])).toEqual({ shotArgs: ["x"], appArgs: [] });
});

// TEST_POINT: empty input must not throw.
test("empty input gives empty parts", () => {
  expect(splitShotArgs([])).toEqual({ shotArgs: [], appArgs: [] });
});

const PLAIN = {
  name: "Tasks",
  exe: "atasks",
  version: "0.1.0",
  hasIcon: true,
  isMenuBarAgent: true,
  usage: { NSCameraUsageDescription: "To see." },
  allowsLocalNetworking: false,
};

const PLAIN_TEXT = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>atasks</string>
  <key>CFBundleIdentifier</key>
  <string>os.a.atasks</string>
  <key>CFBundleName</key>
  <string>Tasks</string>
  <key>CFBundleDisplayName</key>
  <string>Tasks</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>NSMicrophoneUsageDescription</key>
  <string>Tasks uses the microphone only when you ask it to record.</string>
  <key>NSCameraUsageDescription</key>
  <string>To see.</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>LSUIElement</key>
  <true/>
</dict>
</plist>
`;

test("an app that asks for nothing keeps its Info.plist byte for byte", () => {
  expect(infoPlist(PLAIN)).toBe(PLAIN_TEXT);
});

test("local networking adds one entry and changes nothing else", () => {
  const entry = `  <key>NSAppTransportSecurity</key>
  <dict>
    <key>NSAllowsLocalNetworking</key>
    <true/>
  </dict>
`;
  expect(infoPlist({ ...PLAIN, allowsLocalNetworking: true })).toBe(PLAIN_TEXT.replace("</dict>\n</plist>", `${entry}</dict>\n</plist>`));
});
