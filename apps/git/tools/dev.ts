import { runDev } from "../../Core/tools/dev";
import { config } from "./cargo-args";
import { runDemo } from "./demo";

const [command, ...rest] = process.argv.slice(2);
if (command === "demo") {
  await runDemo(config, rest);
} else {
  runDev(config);
}
