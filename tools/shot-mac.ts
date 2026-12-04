import { spawn } from "node:child_process";
import { tmpdir } from "node:os";
import { join, parse } from "node:path";

const USAGE = `bun shot.ts [--out file.png] [--keys Down,Right,Space] [--each] [--size 1300x800]
            [--settle ms] [--keep] [--inspect structure|issues|off] -- <exe> [app args...]`;

const KEY_CODES: Record<string, number> = {
  Up: 126, Down: 125, Left: 123, Right: 124, Home: 115, End: 119,
  Space: 49, Enter: 36, Backspace: 51, Delete: 117, Escape: 53, Tab: 48, F12: 111,
};

function findWindow(pid: number): number | null {
  const script = `
import CoreGraphics
let pid = Int32(CommandLine.arguments[1])!
let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
var best: Int? = nil
var area = 0.0
for w in list {
  guard let owner = w[kCGWindowOwnerPID as String] as? Int32, owner == pid,
        let layer = w[kCGWindowLayer as String] as? Int, layer == 0,
        let num = w[kCGWindowNumber as String] as? Int,
        let b = w[kCGWindowBounds as String] as? [String: Any],
        let width = b["Width"] as? Double, let height = b["Height"] as? Double else { continue }
  if min(width, height) >= 200 && width * height > area {
    area = width * height
    best = num
  }
}
if let best { print(best) }
`;
  const res = Bun.spawnSync(["swift", "-e", script, String(pid)], { stdout: "pipe", stderr: "pipe" });
  const text = res.stdout.toString().trim();
  const id = Number(text);
  return text && Number.isFinite(id) ? id : null;
}

function press(pid: number, name: string) {
  const code = KEY_CODES[name];
  const action = code !== undefined
    ? `key code ${code}`
    : name.length === 1
      ? `keystroke "${name.toLowerCase()}"`
      : null;
  if (!action) throw new Error(`unsupported key "${name}"`);
  const script = `tell application "System Events" to tell (first process whose unix id is ${pid}) to ${action}`;
  Bun.spawnSync(["osascript", "-e", script], { stdio: ["ignore", "ignore", "ignore"] });
}

function screenLocked(): boolean {
  const res = Bun.spawnSync(["ioreg", "-n", "Root", "-d1"], { stdout: "pipe", stderr: "ignore" });
  return /"CGSSessionScreenIsLocked"\s*=\s*Yes/.test(res.stdout.toString());
}

function frontmostApp(): string | null {
  const script = 'tell application "System Events" to get unix id of first process whose frontmost is true';
  const res = Bun.spawnSync(["osascript", "-e", script], { stdout: "pipe", stderr: "ignore" });
  const pid = res.stdout.toString().trim();
  return res.exitCode === 0 && pid ? pid : null;
}

function giveBackFocus(pid: string | null) {
  if (!pid) return;
  const script = `tell application "System Events" to set frontmost of (first process whose unix id is ${pid}) to true`;
  Bun.spawnSync(["osascript", "-e", script], { stdio: ["ignore", "ignore", "ignore"] });
}

function moveAway(pid: number) {
  const script =
    `tell application "System Events" to tell (first process whose unix id is ${pid}) ` +
    `to set position of window 1 to {${OFFSCREEN_X}, 0}`;
  Bun.spawnSync(["osascript", "-e", script], { stdio: ["ignore", "ignore", "ignore"] });
}

const OFFSCREEN_X = -20000;
const RESIZE_SETTLE_MS = 300;

function resize(pid: number, width: number, height: number) {
  const script =
    `tell application "System Events" to tell (first process whose unix id is ${pid}) ` +
    `to set size of window 1 to {${width}, ${height}}`;
  const res = Bun.spawnSync(["osascript", "-e", script], { stdout: "ignore", stderr: "pipe" });
  if (res.exitCode !== 0) throw new Error(`resize failed: ${res.stderr.toString().trim()}`);
}

function capture(wid: number, path: string) {
  const res = Bun.spawnSync(["screencapture", "-l", String(wid), "-x", "-o", path], { stderr: "pipe" });
  if (res.exitCode !== 0) {
    throw new Error(`screencapture failed: ${res.stderr.toString().trim()}`);
  }
}

export async function runMacShot(argv: string[]) {
  const split = argv.indexOf("--");
  if (split < 0 || split === argv.length - 1) {
    console.error(USAGE);
    process.exit(2);
  }
  const flags = argv.slice(0, split);
  const command = argv.slice(split + 1);
  const value = (name: string) => {
    const at = flags.indexOf(name);
    return at < 0 ? undefined : flags[at + 1];
  };
  const out = value("--out") ?? join(tmpdir(), "shot.png");
  const keys = (value("--keys") ?? "").split(",").filter(Boolean);
  const settle = Number(value("--settle") ?? 400);
  const keep = flags.includes("--keep");
  const inspect = value("--inspect");
  const report = inspect ? join(parse(out).dir, `${parse(out).name}.txt`) : undefined;
  const env = report ? { ...process.env, UI_KIT_INSPECT: inspect, UI_KIT_INSPECT_REPORT: report } : process.env;

  const background = flags.includes("--background");
  if (background && keys.length > 0) {
    throw new Error("--keys go to the frontmost app, so they cannot be used with --background");
  }
  if (screenLocked()) {
    throw new Error("the screen is locked, so windows cannot be captured; unlock it and run again");
  }
  const previous = background ? frontmostApp() : null;
  const app = spawn(command[0], command.slice(1), { detached: keep, stdio: "ignore", env });
  const pid = app.pid ?? -1;
  try {
    await shoot();
  } catch (error) {
    app.kill();
    throw error;
  }
  if (keep) app.unref();
  else app.kill();
  process.exit(0);

  async function shoot() {
  let wid: number | null = null;
  for (let waited = 0; !wid && waited < 15000; waited += 100) {
    await Bun.sleep(100);
    wid = findWindow(pid);
  }
  if (!wid) {
    throw new Error(`${command[0]} did not open a window within 15 s`);
  }
  const size = value("--size")?.split("x").map(Number);
  if (size?.length === 2 && size.every(Number.isFinite)) {
    resize(pid, size[0], size[1]);
    await Bun.sleep(RESIZE_SETTLE_MS);
    resize(pid, size[0], size[1]);
  }
  if (background) {
    moveAway(pid);
    giveBackFocus(previous);
  }
  await Bun.sleep(settle);
  const { dir, name } = parse(out);
  for (const [index, key] of keys.entries()) {
    press(pid, key);
    await Bun.sleep(settle);
    if (flags.includes("--each")) capture(wid, join(dir, `${name}-${index + 1}.png`));
  }
  capture(wid, out);
  console.log(`saved ${out}`);
  if (report) console.log(`layout report ${report}`);
  }
}
