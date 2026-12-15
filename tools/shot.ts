import { join } from "node:path";

const argv = Bun.argv.slice(2);
if (process.platform === "win32") {
  const result = Bun.spawnSync(["bun", join(import.meta.dir, "shot-win.ts"), ...argv], {
    stdio: ["inherit", "inherit", "inherit"],
  });
  process.exit(result.exitCode ?? 1);
} else if (process.platform === "darwin") {
  const { runMacShot } = await import("./shot-mac");
  await runMacShot(argv);
} else {
  console.error(`shot.ts is not supported on ${process.platform}`);
  process.exit(2);
}
