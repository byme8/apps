import { randomBytes } from "node:crypto";
import { type IncomingMessage, type ServerResponse, createServer } from "node:http";
import type { AddressInfo } from "node:net";

import { logError } from "../log";
import { same } from "../socket";
import { Refused, bodyOf, headersWith, requireLocal, secretIn } from "./access";
import { type Serving, serve } from "./serving";

export type Bridged = {
  headers: Record<string, string>;
  urlOf(server: string): string;
  close(): void;
};

const HOST = "127.0.0.1";
const SECRET_BYTES = 32;

export class Bridge {
  private readonly open = new Map<string, Serving>();
  private address: Promise<string> | undefined;

  async serve(serving: Serving): Promise<Bridged> {
    this.address ??= this.listen();

    const address = await this.address;
    const secret = randomBytes(SECRET_BYTES).toString("base64url");

    this.open.set(secret, serving);

    return {
      headers: headersWith(secret),
      urlOf: (server) => `http://${address}/${server}`,
      close: () => void this.open.delete(secret),
    };
  }

  private listen(): Promise<string> {
    const server = createServer((request, response) => {
      void this.take(request, response);
    });

    return new Promise((resolve, reject) => {
      server.once("error", reject);

      server.listen(0, HOST, () => {
        server.unref();
        resolve(`${HOST}:${(server.address() as AddressInfo).port}`);
      });
    });
  }

  private async take(request: IncomingMessage, response: ServerResponse): Promise<void> {
    try {
      await this.answer(request, response);
    } catch (error) {
      if (!(error instanceof Refused)) {
        logError("the bridge", error);
      }

      if (!response.headersSent) {
        const status = error instanceof Refused ? error.status : 500;

        response.writeHead(status, { Connection: "close" });
      }

      response.end();
    }
  }

  private async answer(request: IncomingMessage, response: ServerResponse): Promise<void> {
    requireLocal(request.headers, (await this.address) ?? "");

    const serving = this.servingFor(secretIn(request.headers));
    const tools = serving.servers.find(({ name }) => request.url === `/${name}`);

    if (!tools) {
      throw new Refused(404);
    }

    if (request.method !== "POST") {
      throw new Refused(405);
    }

    await serve(tools, serving, { request, response, body: await bodyOf(request) });
  }

  private servingFor(given: string): Serving {
    const found = [...this.open].filter(([secret]) => same(given, secret));
    const [, serving] = found[0] ?? [];

    if (!serving) {
      throw new Refused(401);
    }

    return serving;
  }
}

export const bridge = new Bridge();
