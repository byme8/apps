import { claude } from "./claude";
import { fakeProvider } from "./fake";
import { secondWay } from "./fake/environment";
import { Library } from "./fake/library";
import { FIRST, SECOND } from "./fake/persona";
import type { Provider } from "./provider";

const FAKE_FLAG = "--fake";
const CONSOLE_FLAG = "--console";
const SCENARIOS_FLAG = "--scenarios";
const SESSIONS_FLAG = "--sessions";

function valueOf(args: readonly string[], flag: string): string | undefined {
  const at = args.indexOf(flag);

  return at < 0 ? undefined : args[at + 1];
}

export function providersFor(args: readonly string[]): readonly Provider[] {
  if (!args.includes(FAKE_FLAG)) {
    return [claude];
  }

  const library = new Library(valueOf(args, SCENARIOS_FLAG));

  const settings = {
    sessions: valueOf(args, SESSIONS_FLAG),
    hasConsole: args.includes(CONSOLE_FLAG),
  };

  const personas = secondWay() === "none" ? [FIRST] : [FIRST, SECOND];

  return personas.map((persona) => fakeProvider(settings, persona, library));
}
