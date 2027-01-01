import { createHash, timingSafeEqual } from "node:crypto";
import { type IncomingHttpHeaders, createServer } from "node:http";
import type { AddressInfo } from "node:net";
import type { Duplex } from "node:stream";

import { type WebSocket, WebSocketServer } from "ws";

const HOST = "127.0.0.1";
const MAX_FRAME_BYTES = 64 * 1024 * 1024;

const REFUSALS = {
  401: "Unauthorized",
  403: "Forbidden",
  409: "Conflict",
  426: "Upgrade Required",
} as const;

type Refusal = keyof typeof REFUSALS;

function digest(text: string): Buffer {
  return createHash("sha256").update(text).digest();
}

export function same(given: string, expected: string): boolean {
  return timingSafeEqual(digest(given), digest(expected));
}

function refusalOf(headers: IncomingHttpHeaders, token: string): Refusal | undefined {
  if (headers.origin !== undefined) {
    return 403;
  }

  if (!same(headers.authorization ?? "", `Bearer ${token}`)) {
    return 401;
  }

  return undefined;
}

function refuse(socket: Duplex, status: Refusal): void {
  const head = [`HTTP/1.1 ${status} ${REFUSALS[status]}`, "Connection: close", "Content-Length: 0"];

  socket.on("error", () => socket.destroy());
  socket.end(`${head.join("\r\n")}\r\n\r\n`);
}

export function listen(token: string, connected: (client: WebSocket) => void): Promise<number> {
  const server = createServer((_, response) => {
    response.writeHead(426, { Connection: "close" }).end();
  });

  const sockets = new WebSocketServer({
    noServer: true,
    maxPayload: MAX_FRAME_BYTES,
    perMessageDeflate: false,
  });

  let taken = false;

  server.on("upgrade", (request, socket, head) => {
    const refusal = refusalOf(request.headers, token) ?? (taken ? 409 : undefined);

    if (refusal) {
      refuse(socket, refusal);

      return;
    }

    taken = true;
    sockets.handleUpgrade(request, socket, head, connected);
  });

  return new Promise((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, HOST, () => resolve((server.address() as AddressInfo).port));
  });
}
