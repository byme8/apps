import { randomUUID } from "node:crypto";
import { chmod, mkdir, mkdtemp, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, sep } from "node:path";
import { fileURLToPath } from "node:url";

import { PROTOCOL_VERSION, type SessionOption, type Update } from "../../../src/protocol";
import { Client } from "../client";
import { type Running, startServer } from "../server";
import { PlayedCodex } from "./played";

const PREFIX = "harness-codex-";
const RELAY = fileURLToPath(new URL("./relay.ts", import.meta.url));
const HURRY = fileURLToPath(new URL("./hurry.ts", import.meta.url));
const VERSION = "codex-cli 0.179.0";

export const THREAD = 1;

export type Opened = { session: string; options: SessionOption[]; mark?: string; read: string[] };
type Setup = { args?: (root: string) => string[]; hurried?: boolean };

type Resumed = {
  thread?: number;
  session: string;
  mark?: string;
  sent: string[];
  symbols?: boolean;
  fork?: boolean;
};

type DataOf<Event extends Update["event"]> = Extract<Update, { event: Event }>["data"];

export async function inFolder(body: (root: string) => Promise<void>): Promise<void> {
  const base = await realpath(tmpdir());
  const root = await mkdtemp(join(base, PREFIX));

  try {
    await body(root);
  } finally {
    if (root.startsWith(`${base}${sep}${PREFIX}`)) {
      await rm(root, { recursive: true, force: true });
    }
  }
}

export async function writeCodex(bin: string, version: string, socket = ""): Promise<void> {
  const program = join(bin, "codex");
  const play = `play(${JSON.stringify(version)}, ${JSON.stringify(socket)});`;

  await mkdir(bin, { recursive: true });

  await writeFile(
    program,
    `#!${process.execPath}\nimport { play } from ${JSON.stringify(RELAY)};\n${play}\n`,
  );

  await chmod(program, 0o755);
}

export async function write(path: string, text: string): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, text);
}

type Parts = Pick<CodexRoom, "root" | "codex" | "server" | "client">;

export class CodexRoom {
  private messages = 0;

  readonly root: string;
  readonly codex: PlayedCodex;
  readonly server: Running;
  readonly client: Client;

  constructor({ root, codex, server, client }: Parts) {
    this.root = root;
    this.codex = codex;
    this.server = server;
    this.client = client;
  }

  get folder(): string {
    return join(this.root, "work");
  }

  get home(): string {
    return join(this.root, "home");
  }

  open(thread = THREAD, more: { symbols?: boolean } = {}): Promise<Opened> {
    const params = { thread, harness: "codex", folder: this.folder, ...more };

    return this.client.call("create", params) as Promise<Opened>;
  }

  resume(known: Resumed): Promise<Opened> {
    const params = { thread: THREAD, harness: "codex", folder: this.folder, ...known };

    return this.client.call("resume", params) as Promise<Opened>;
  }

  async say(text = "Go", context?: string): Promise<string> {
    const uuid = randomUUID();
    const at = this.codex.requests("turn/start").length;

    this.messages += 1;

    await this.client.call("prompt", {
      thread: THREAD,
      message: this.messages,
      uuid,
      text,
      ...(context === undefined ? {} : { context }),
    });

    await this.codex.request("turn/start", at);

    return uuid;
  }

  async steer(text: string): Promise<{ uuid: string; message: number }> {
    const uuid = randomUUID();

    this.messages += 1;

    const message = this.messages;

    await this.call("steer", { message, uuid, text });

    return { uuid, message };
  }

  call(method: string, params: object = {}): Promise<unknown> {
    return this.client.call(method, { thread: THREAD, ...params });
  }

  async set(option: string, value: string | boolean): Promise<SessionOption[]> {
    const told = (await this.call("setOption", { option, value })) as { options: SessionOption[] };

    return told.options;
  }

  async next<Event extends Update["event"]>(event: Event): Promise<DataOf<Event>> {
    return (await this.client.next(THREAD, event)).data as DataOf<Event>;
  }

  all<Event extends Update["event"]>(event: Event): DataOf<Event>[] {
    const heard = this.client.eventsOf(THREAD).filter((update) => update.event === event);

    return heard.map(({ data }) => data as DataOf<Event>);
  }

  async settled(): Promise<void> {
    await this.codex.settled();
    await this.client.send("refresh", {});
  }
}

export async function withCodex(
  body: (room: CodexRoom) => Promise<void>,
  { args, hurried = false }: Setup = {},
): Promise<void> {
  await inFolder(async (root) => {
    const codex = new PlayedCodex();
    const places = ["work", "home", "codex-home", "data"].map((name) => join(root, name));
    const [, home = "", codexHome = "", data = ""] = places;
    const socket = join(root, "s");

    await Promise.all(places.map((place) => mkdir(place)));
    await writeCodex(join(root, "bin"), VERSION, socket);
    await codex.listen(socket);

    const server = await startServer(args?.(root) ?? [], {
      ...(hurried ? { BUN_OPTIONS: `--preload=${HURRY}` } : {}),
      PATH: join(root, "bin"),
      HOME: home,
      CODEX_HOME: codexHome,
      HARNESS_DATA_DIR: data,
    });

    let client: Client | undefined;

    try {
      client = await Client.connect(server.port, server.token);
      await client.call("hello", { version: PROTOCOL_VERSION });
      await body(new CodexRoom({ root, codex, server, client }));
    } finally {
      client?.close();
      await server.stop();
      codex.close();
    }
  });
}
