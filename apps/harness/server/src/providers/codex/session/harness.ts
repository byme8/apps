import { fileURLToPath } from "node:url";

import { type Bridged, bridge } from "../../../bridge/bridge";
import type { Ask } from "../../../protocol";
import { harnessTools } from "../../tools/harness";
import { lookUpTools } from "../../tools/lookup";
import type { Origin, ToolServer } from "../../tools/shared";
import type { Link } from "../link/link";
import { ASKING_TOOLS } from "../symbols/asking";
import type { CodexSymbols } from "../symbols/symbols";
import { type OwnServers, namesFor } from "../tools/own";

const FOLDER = "codex/sandbox-state-meta";
const ABOUT_KEY = "harness_symbol_tools";
const START_WAIT_S = 20;
const CALL_WAIT_S = 120;

function textOf(value: unknown): string | undefined {
  return typeof value === "string" ? value : undefined;
}

function pathOf(uri: unknown): string | undefined {
  const given = textOf(uri);

  return given?.startsWith("file:") ? fileURLToPath(given) : given;
}

function originOf(meta: Record<string, unknown>, main: string): Origin {
  const call = textOf(meta.callId);
  const caller = textOf(meta.threadId);
  const agent = caller === main ? undefined : caller;
  const folder = pathOf((meta[FOLDER] as { sandboxCwd?: unknown } | undefined)?.sandboxCwd);

  return { ...(call ? { call } : {}), ...(agent ? { agent } : {}), ...(folder ? { folder } : {}) };
}

function callsOf({ name = "", timeout }: Partial<ToolServer> = {}): object {
  const asking = ASKING_TOOLS[name];

  return {
    tool_timeout_sec: timeout === undefined ? CALL_WAIT_S : timeout / 1000,
    default_tools_approval_mode: "approve",
    ...(asking === undefined ? {} : { tools: { [asking]: { approval_mode: "prompt" } } }),
  };
}

export class HarnessServers {
  own: OwnServers = new Map();
  isTold = false;
  private bridged: Bridged | undefined;
  private over = false;

  constructor(
    private readonly ask: Ask,
    private readonly thread: () => string,
    private readonly symbols: CodexSymbols | undefined,
  ) {}

  get about(): string[] {
    return this.symbols?.about ?? [];
  }

  forTurn(): object {
    if (this.isTold) {
      return {};
    }

    const value = this.about.join("\n\n");

    return { additionalContext: value ? { [ABOUT_KEY]: { value, kind: "application" } } : {} };
  }

  async requireClosed(link: Link, thread: string): Promise<void> {
    await this.symbols?.requireClosed(link, thread);
  }

  async settingsBeside(taken: string[]): Promise<object> {
    const { symbols } = this;
    const servers = [lookUpTools(this.ask), harnessTools(this.ask), ...(symbols?.servers ?? [])];

    const own = namesFor(
      servers.map(({ name }) => name),
      taken,
    );

    const bridged = await bridge.serve({
      servers,
      originOf: (meta) => originOf(meta, this.thread()),
      experimental: { [FOLDER]: {} },
    });

    this.close();
    this.bridged = bridged;
    this.own = own;

    if (this.over) {
      bridged.close();
    }

    const settings = [...own].map(([name, server]) => [
      name,
      {
        url: bridged.urlOf(server),
        http_headers: bridged.headers,
        startup_timeout_sec: START_WAIT_S,
        ...callsOf(servers.find(({ name: given }) => given === server)),
      },
    ]);

    return { mcp_servers: Object.fromEntries(settings), ...symbols?.settingsWith(own) };
  }

  stopRun(id: string): boolean {
    return this.symbols?.stopRun(id) ?? false;
  }

  end(): void {
    this.over = true;
    this.symbols?.stop();
    this.close();
  }

  private close(): void {
    this.bridged?.close();
    this.bridged = undefined;
  }
}
