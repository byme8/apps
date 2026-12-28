import { join } from "node:path";

import { runDev } from "../../../tools/dev";
import { config } from "./cargo-args";

function testsFirst(): void {
  const [command, ...rest] = process.argv.slice(2);

  if (command !== "test" || rest.length > 0) {
    return;
  }

  for (const folder of ["server", "web"]) {
    const result = Bun.spawnSync(["bun", "run", "test"], {
      cwd: join(config.root, folder),
      stdio: ["inherit", "inherit", "inherit"],
    });

    if (result.exitCode !== 0) {
      process.exit(result.exitCode ?? 1);
    }
  }
}

const [command, ...names] = process.argv.slice(2);

if (command === "snapshot") {
  const { takeSnapshots } = await import("./snapshots");

  process.exit(await takeSnapshots(names));
}

if (command === "check") {
  const { runChecks } = await import("./checks/support/run");

  process.exit(await runChecks(names));
}

if (command === "live") {
  const { live } = await import("./live");

  process.exit(await live(names));
}

testsFirst();
await runDev(config);
