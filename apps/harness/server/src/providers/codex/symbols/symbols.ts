import type { Ask } from "../../../protocol";
import type { RunSettings } from "../../../workers/types";
import type { Sink } from "../../provider";
import type { ToolServer } from "../../tools/shared";
import type { Background } from "../background/background";
import { ABOUT_SYMBOLS, symbolLooks } from "../../tools/symbols/look";
import { ABOUT_WORKERS } from "../../tools/workers/tools";
import type { Link } from "../link/link";
import type { OwnServers } from "../tools/own";
import { ABOUT_LIMITS } from "./about";
import type { CallerOf } from "./caller";
import { editServer } from "./edits";
import { GUARD_SERVER, guardServer } from "./guard";
import { OwnHooks } from "./hooks";
import { CodexWorkers } from "./workers";

type Desk = {
  ask: Ask;
  session: string;
  sink: Sink;
  callerOf: CallerOf;
  background: () => Background;
  runs: RunSettings | undefined;
};

const LONGEST_CALL_MS = 24 * 60 * 60 * 1000;

export class CodexSymbols {
  readonly servers: ToolServer[];
  readonly about: string[];
  private readonly workers: CodexWorkers | undefined;
  private hooks: OwnHooks | undefined;

  constructor({ runs, ...desk }: Desk) {
    const { ask, session } = desk;

    this.workers = runs && new CodexWorkers({ ...desk, runs });

    this.servers = [
      symbolLooks(ask, session),
      { ...editServer(desk), timeout: LONGEST_CALL_MS },
      ...(this.workers ? [this.workers.server()] : []),
      guardServer(desk),
    ];

    this.about = [ABOUT_SYMBOLS, ...(this.workers ? [ABOUT_WORKERS] : []), ABOUT_LIMITS];
  }

  settingsWith(own: OwnServers): object {
    const [guard = GUARD_SERVER] = [...own].find(([, server]) => server === GUARD_SERVER) ?? [];

    this.hooks = new OwnHooks(guard);

    return { "features.shell_tool": false, hooks: this.hooks.settings };
  }

  async requireClosed(link: Link, thread: string): Promise<void> {
    await this.hooks?.require(link, thread);
  }

  stopRun(id: string): boolean {
    return this.workers?.stopRun(id) ?? false;
  }

  stop(): void {
    this.workers?.stop();
  }
}
