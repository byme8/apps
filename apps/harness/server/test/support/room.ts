import { randomUUID } from "node:crypto";
import { mkdtemp, mkdir, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";

import { PROTOCOL_VERSION } from "../../src/protocol";
import { Client } from "./client";
import { writeScenes } from "./scenes";
import { type Running, startServer } from "./server";

const TINY_PNG = [
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQ",
  "DwAEhQGAhKmMIQAAAABJRU5ErkJggg==",
].join("");

export type Room = {
  server: Running;
  client: Client;
  root: string;
  folder: string;
  picture: string;
};

export async function open(room: Room, thread: number): Promise<void> {
  const params = { thread, harness: "fake", folder: room.folder };

  await room.client.call("create", params);
}

export async function say(room: Room, thread: number, text: string): Promise<unknown> {
  const params = { thread, message: 1, uuid: randomUUID(), text };

  return room.client.call("prompt", params);
}

export async function inRoom(body: (room: Room) => Promise<void>): Promise<void> {
  const base = await realpath(tmpdir());
  const root = await mkdtemp(join(base, "harness-test-"));
  const folder = join(root, "work");
  const picture = join(root, "picture.png");
  const options = ["--fake", "--scenarios", join(root, "scenes"), "--sessions", join(root, "kept")];

  await mkdir(folder);
  await writeFile(picture, Buffer.from(TINY_PNG, "base64"));
  await writeScenes(join(root, "scenes"));

  const server = await startServer(options);
  let client: Client | undefined;

  try {
    client = await Client.connect(server.port, server.token);
    await client.call("hello", { version: PROTOCOL_VERSION });
    await body({ server, client, root, folder, picture });
  } finally {
    client?.close();
    await server.stop();

    if (root.startsWith(`${base}${sep}harness-test-`)) {
      await rm(root, { recursive: true, force: true });
    }
  }
}
