import type { WebSocket } from "ws";

import { LimitChecks } from "./checks/limits";
import { logError } from "./log";
import { OfferChecks } from "./checks/offers";
import { frameOf } from "./outgoing";
import type { Outgoing } from "./protocol";
import { providersFor } from "./providers";
import { Requests } from "./requests";
import { Sessions } from "./sessions";
import { SmallRequests } from "./small";
import { listen } from "./socket";
import { readToken } from "./token";
import { isWorkerProcess, workerProcess } from "./workers/child";

const CLOSE_WAIT_MS = 1000;

const providers = providersFor(process.argv.slice(2));
const sessions = new Sessions(providers, send);
const small = new SmallRequests(providers);
const limits = new LimitChecks(providers);
const offers = new OfferChecks(providers);
const requests = new Requests(sessions, { small, limits, offers }, () => void stop(0));
let app: WebSocket | undefined;
let stopping = false;

function send(message: Outgoing): void {
  if (!app || app.readyState !== app.OPEN) {
    return;
  }

  const frame = frameOf(message);

  if (frame !== undefined) {
    app.send(frame);
  }
}

async function stop(code: number): Promise<void> {
  if (stopping) {
    return;
  }

  stopping = true;

  const overdue = new Promise((resolve) => setTimeout(resolve, CLOSE_WAIT_MS));

  const ended = [small.stopAll(), limits.stopAll(), offers.stopAll(), sessions.closeAll()];

  await Promise.race([Promise.all(ended), overdue]);
  process.exit(code);
}

function connected(client: WebSocket): void {
  app = client;

  client.on("message", (data) => void requests.reply(data.toString()).then(send));
  client.on("error", (error) => logError("the socket", error));
  client.on("close", () => void stop(0));
}

async function start(): Promise<void> {
  const token = await readToken(process.stdin);

  if (!token) {
    return stop(1);
  }

  const port = await listen(token, connected);

  process.stdout.write(`${JSON.stringify({ port })}\n`);
}

function serve(): void {
  process.on("unhandledRejection", (error) => logError("a background task", error));

  process.on("uncaughtException", (error) => {
    logError("the server", error);
    void stop(1);
  });

  process.stdin.on("end", () => void stop(0));
  process.stdin.on("close", () => void stop(0));

  start().catch((error: unknown) => {
    logError("the server did not start", error);
    void stop(1);
  });
}

if (isWorkerProcess()) {
  workerProcess();
} else {
  serve();
}
