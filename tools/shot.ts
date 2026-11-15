import { dlopen, FFIType, JSCallback } from "bun:ffi";
import { spawn } from "node:child_process";
import { deflateSync } from "node:zlib";
import { tmpdir } from "node:os";
import { join, parse } from "node:path";

const USAGE = `bun shot.ts [--out file.png] [--keys Down,Right,Space] [--each] [--size 1300x800]
            [--settle ms] [--keep] [--inspect structure|issues|off] -- <exe> [app args...]

Launches the app, posts the keys to its window one at a time, and saves the window as a PNG.
The window does not need focus and may be covered by other windows.
  --each    also save a frame after every key (file-1.png, file-2.png, ...)
  --inspect start with the ui-kit inspector in that view and save its layout report next to
            the PNG (file.txt); "off" saves the report without drawing the overlay
  --settle  wait after launch and after each key, default 400
  --keep    leave the app running
  --visible keep the window on screen; by default it is moved beyond the desktop as soon as it opens`;

const { ptr: P, u32, i32, i64, u64, bool } = FFIType;

const user32 = dlopen("user32.dll", {
  SetProcessDPIAware: { args: [], returns: bool },
  SetProcessDpiAwarenessContext: { args: [i64], returns: bool },
  EnumWindows: { args: [P, i64], returns: bool },
  GetWindowThreadProcessId: { args: [P, P], returns: u32 },
  IsWindowVisible: { args: [P], returns: bool },
  GetWindowRect: { args: [P, P], returns: bool },
  SetWindowPos: { args: [P, P, i32, i32, i32, i32, u32], returns: bool },
  PrintWindow: { args: [P, P, u32], returns: bool },
  PostMessageW: { args: [P, u32, u64, i64], returns: bool },
  MapVirtualKeyW: { args: [u32, u32], returns: u32 },
  GetSystemMetrics: { args: [i32], returns: i32 },
  GetDC: { args: [P], returns: P },
  ReleaseDC: { args: [P, P], returns: i32 },
}).symbols;

const gdi32 = dlopen("gdi32.dll", {
  CreateCompatibleDC: { args: [P], returns: P },
  CreateCompatibleBitmap: { args: [P, i32, i32], returns: P },
  SelectObject: { args: [P, P], returns: P },
  GetDIBits: { args: [P, P, u32, u32, P, P, u32], returns: i32 },
  DeleteObject: { args: [P], returns: bool },
  DeleteDC: { args: [P], returns: bool },
}).symbols;

const KEYS: Record<string, number> = {
  Up: 0x26, Down: 0x28, Left: 0x25, Right: 0x27, Home: 0x24, End: 0x23,
  Space: 0x20, Enter: 0x0d, Backspace: 0x08, Delete: 0x2e, Escape: 0x1b, Tab: 0x09, F12: 0x7b,
  ...Object.fromEntries([..."ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"].map((c) => [c, c.charCodeAt(0)])),
};
const EXTENDED = new Set([0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x2d, 0x2e]);

type Window = NonNullable<ReturnType<typeof user32.GetDC>>;

function windowSize(hwnd: Window): [number, number] {
  const rect = new Int32Array(4);
  user32.GetWindowRect(hwnd, rect);
  return [rect[2] - rect[0], rect[3] - rect[1]];
}

const MIN_MAIN_WINDOW_SIDE = 200;

function findWindow(pid: number): Window | null {
  let found: Window | null = null;
  let largest = 0;
  const owner = new Uint32Array(1);
  const visit = new JSCallback(
    (hwnd: Window) => {
      user32.GetWindowThreadProcessId(hwnd, owner);
      if (owner[0] !== pid || !user32.IsWindowVisible(hwnd)) return true;
      const [width, height] = windowSize(hwnd);
      if (Math.min(width, height) >= MIN_MAIN_WINDOW_SIDE && width * height > largest) {
        largest = width * height;
        found = hwnd;
      }
      return true;
    },
    { args: [P, i64], returns: bool },
  );
  user32.EnumWindows(visit.ptr, 0);
  visit.close();
  return found;
}

function capture(hwnd: Window): { width: number; height: number; rgba: Uint8Array } {
  const [width, height] = windowSize(hwnd);
  const screen = user32.GetDC(null);
  const memory = gdi32.CreateCompatibleDC(screen);
  const bitmap = gdi32.CreateCompatibleBitmap(screen, width, height);
  const previous = gdi32.SelectObject(memory, bitmap);
  const PW_RENDERFULLCONTENT = 2;
  user32.PrintWindow(hwnd, memory, PW_RENDERFULLCONTENT);
  gdi32.SelectObject(memory, previous);

  const header = new DataView(new ArrayBuffer(40));
  header.setUint32(0, 40, true);
  header.setInt32(4, width, true);
  header.setInt32(8, -height, true);
  header.setUint16(12, 1, true);
  header.setUint16(14, 32, true);
  const rgba = new Uint8Array(width * height * 4);
  gdi32.GetDIBits(screen, bitmap, 0, height, rgba, new Uint8Array(header.buffer), 0);
  gdi32.DeleteObject(bitmap);
  gdi32.DeleteDC(memory);
  user32.ReleaseDC(null, screen);

  for (let i = 0; i < rgba.length; i += 4) {
    const blue = rgba[i];
    rgba[i] = rgba[i + 2];
    rgba[i + 2] = blue;
    rgba[i + 3] = 255;
  }
  return { width, height, rgba };
}

function png({ width, height, rgba }: ReturnType<typeof capture>): Uint8Array {
  const stride = width * 4;
  const scanlines = new Uint8Array((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    scanlines.set(rgba.subarray(y * stride, (y + 1) * stride), y * (stride + 1) + 1);
  }
  const chunk = (type: string, data: Uint8Array) => {
    const body = new Uint8Array(4 + data.length);
    body.set(new TextEncoder().encode(type));
    body.set(data, 4);
    const out = new Uint8Array(12 + data.length);
    const view = new DataView(out.buffer);
    view.setUint32(0, data.length);
    out.set(body, 4);
    view.setUint32(8 + data.length, Bun.hash.crc32(body));
    return out;
  };
  const header = new DataView(new ArrayBuffer(13));
  header.setUint32(0, width);
  header.setUint32(4, height);
  header.setUint8(8, 8);
  header.setUint8(9, 6);
  return Buffer.concat([
    new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", new Uint8Array(header.buffer)),
    chunk("IDAT", deflateSync(scanlines)),
    chunk("IEND", new Uint8Array(0)),
  ]);
}

function press(hwnd: Window, name: string) {
  const code = KEYS[name];
  if (code === undefined) throw new Error(`unsupported key "${name}"; use ${Object.keys(KEYS).join(", ")}`);
  const scan = user32.MapVirtualKeyW(code, 0);
  const down = 1 | (scan << 16) | (EXTENDED.has(code) ? 1 << 24 : 0);
  const WM_KEYDOWN = 0x100;
  const WM_KEYUP = 0x101;
  user32.PostMessageW(hwnd, WM_KEYDOWN, code, down);
  user32.PostMessageW(hwnd, WM_KEYUP, code, BigInt(down) | 0xc0000000n);
}

const argv = Bun.argv.slice(2);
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
const size = value("--size")?.split("x").map(Number);

const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = -4;
if (!user32.SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) {
  user32.SetProcessDPIAware();
}
const keep = flags.includes("--keep");
const inspect = value("--inspect");
const report = inspect ? join(parse(out).dir, `${parse(out).name}.txt`) : undefined;
const env = report
  ? { ...process.env, UI_KIT_INSPECT: inspect, UI_KIT_INSPECT_REPORT: report }
  : process.env;
const app = spawn(command[0], command.slice(1), { detached: keep, stdio: "ignore", env });
let hwnd: Window | null = null;
for (let waited = 0; !hwnd && waited < 15000; waited += 50) {
  await Bun.sleep(50);
  hwnd = findWindow(app.pid ?? -1);
}
if (!hwnd) {
  app.kill();
  throw new Error(`${command[0]} did not open a window within 15 s`);
}

const SWP_NOZORDER_NOACTIVATE = 0x14;
const SWP_NOMOVE = 0x2;
const SWP_NOSIZE = 0x1;
if (!flags.includes("--visible")) {
  const SM_XVIRTUALSCREEN = 76;
  const SM_CXVIRTUALSCREEN = 78;
  const beyond = user32.GetSystemMetrics(SM_XVIRTUALSCREEN) + user32.GetSystemMetrics(SM_CXVIRTUALSCREEN) + 100;
  user32.SetWindowPos(hwnd, null, beyond, 0, 0, 0, SWP_NOZORDER_NOACTIVATE | SWP_NOSIZE);
}
if (size) {
  user32.SetWindowPos(hwnd, null, 0, 0, size[0], size[1], SWP_NOZORDER_NOACTIVATE | SWP_NOMOVE);
}
const window = hwnd;
// WORKAROUND: PrintWindow returns a black frame for a window that has not presented recently; asking again a moment later returns the real content.
async function snapshot(patience: number) {
  for (let waited = 0; ; waited += 40) {
    const frame = capture(window);
    const TEXT_BRIGHTNESS = 100;
    for (let i = 0; i < frame.rgba.length; i += 4 * 97) {
      const brightest = Math.max(frame.rgba[i], frame.rgba[i + 1], frame.rgba[i + 2]);
      if (brightest > TEXT_BRIGHTNESS) return frame;
    }
    if (waited >= patience) return null;
    await Bun.sleep(40);
  }
}
if (!(await snapshot(15000))) {
  app.kill();
  throw new Error(`${command[0]} opened a window but never painted it`);
}
await Bun.sleep(settle);

const save = async (path: string) => {
  const frame = (await snapshot(2000)) ?? capture(window);
  await Bun.write(path, png(frame));
  return frame;
};
const { dir, name } = parse(out);
for (const [index, key] of keys.entries()) {
  press(window, key);
  await Bun.sleep(settle);
  if (flags.includes("--each")) await save(join(dir, `${name}-${index + 1}.png`));
}
const shot = await save(out);
console.log(`saved ${out} (${shot.width}x${shot.height})`);
if (report) console.log(`layout report ${report}`);

if (keep) app.unref();
else app.kill();
process.exit(0);
