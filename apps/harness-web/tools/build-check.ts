import { join } from "node:path";

import { runBuildCheck } from "../../../tools/build-check";
import { config } from "./cargo-args";
import { faultsOf } from "./checks/support/run";
import { checkGenerated } from "./generated";

const LARGEST_DIST = 4_500_000;

function checkDist(): string[] {
  const dist = join(config.root, "web", "dist");
  const files = [...new Bun.Glob("**/*").scanSync(dist)];
  const size = files.reduce((sum, file) => sum + Bun.file(join(dist, file)).size, 0);

  return size > LARGEST_DIST ? [`web/dist has ${size} bytes (limit ${LARGEST_DIST})`] : [];
}

const stale = await checkGenerated();
const moved = await faultsOf("pages-stay");
const cut = await faultsOf("pages-grow");

runBuildCheck(config, [
  { name: "generated files", check: () => stale },
  { name: "pages stay in place", check: () => moved },
  { name: "pages are as high as their content", check: () => cut },
  { name: "size of the built UI", check: checkDist },
]);
