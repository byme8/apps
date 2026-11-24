import type { Backend } from "./device";

async function backend(): Promise<Backend> {
  switch (process.platform) {
    case "win32":
      return (await import("./windows")).windows;
    case "linux":
      return (await import("./linux")).linux;
    case "darwin":
      return (await import("./macos")).macos;
    default:
      throw new Error(`monitor-input does not support ${process.platform}`);
  }
}

const hex = (v: number) => `0x${v.toString(16).padStart(2, "0")}`;
const [mode, valueArg] = process.argv.slice(2);
const withDevices = await backend();

if (mode === "set" && valueArg) {
  const value = Number(valueArg);
  let failed = 0;
  await withDevices(async (devices) => {
    for (const [i, d] of devices.entries()) {
      if ((await d.read()) === value) continue;
      if (!(await d.write(value))) {
        failed++;
        console.error(`#${i} ${d.name}: switch failed`);
      }
    }
  });
  process.exit(failed ? 1 : 0);
} else {
  await withDevices(async (devices) => {
    for (const [i, d] of devices.entries()) {
      const now = await d.read();
      const supported = (await d.supported()) ?? "unknown";
      console.log(`#${i} ${d.name}: input ${now === undefined ? "unreadable" : hex(now)}; supported ${supported}`);
    }
  });
}
