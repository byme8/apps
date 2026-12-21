import { claude } from "./claude";
import { fakeProvider } from "./fake";
import type { Provider } from "./provider";

const FAKE_FLAG = "--fake";
const CONSOLE_FLAG = "--console";
const SCENARIOS_FLAG = "--scenarios";

export function providersFor(args: readonly string[]): readonly Provider[] {
  if (!args.includes(FAKE_FLAG)) {
    return [claude];
  }

  const at = args.indexOf(SCENARIOS_FLAG);
  const folder = at < 0 ? undefined : args[at + 1];

  return [fakeProvider(folder, args.includes(CONSOLE_FLAG))];
}
