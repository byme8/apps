import { join } from "node:path";

import { runDev } from "../../../tools/dev";
import { config } from "./cargo-args";

const SERVER = join(config.root, "server");

function serverTestsFirst(): void {
  const [command, ...rest] = process.argv.slice(2);

  if (command !== "test" || rest.length > 0) {
    return;
  }

  const result = Bun.spawnSync(["bun", "run", "test"], {
    cwd: SERVER,
    stdio: ["inherit", "inherit", "inherit"],
  });

  if (result.exitCode !== 0) {
    process.exit(result.exitCode ?? 1);
  }
}

serverTestsFirst();
runDev(config);
