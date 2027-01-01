import type { z } from "zod";

import { log } from "../../../log";
import { RequestError } from "../../../protocol";
import { AppServer, type Starting } from "./process";
import { type Frame, type FrameId, frame } from "./types";

type Waiting = { resolve: (result: unknown) => void; reject: (error: Error) => void };

type Linking = Omit<Starting, "told"> & {
  noticed: (method: string, params: unknown) => void;
  asked?: (id: FrameId, method: string, params: unknown) => boolean;
};

const NOT_HANDLED = -32_601;

function parsed(line: string): Frame | undefined {
  try {
    return frame.parse(JSON.parse(line));
  } catch {
    return undefined;
  }
}

export class Link {
  private readonly waiting = new Map<FrameId, Waiting>();
  private readonly server: AppServer;
  private readonly noticed: Linking["noticed"];
  private readonly asked: Linking["asked"];
  private last = 0;
  private lost: string | undefined;

  constructor({ noticed, asked, ended, ...starting }: Linking) {
    this.noticed = noticed;
    this.asked = asked;

    this.server = new AppServer({
      ...starting,
      told: (line) => this.told(line),
      ended: (reason) => {
        this.ended(reason);
        ended(reason);
      },
    });
  }

  async request<T>(method: string, params: object, answer: z.ZodType<T>): Promise<T> {
    if (this.lost !== undefined) {
      throw new RequestError("agent", this.lost);
    }

    this.last += 1;

    const id = this.last;

    const result = await new Promise<unknown>((resolve, reject) => {
      this.waiting.set(id, { resolve, reject });
      this.server.write({ id, method, params });
    });

    const read = answer.safeParse(result);

    if (!read.success) {
      throw new RequestError("agent", `Codex answered ${method} in a form that is not known.`);
    }

    return read.data;
  }

  notify(method: string): void {
    this.server.write({ method });
  }

  reply(id: FrameId, result: object): void {
    this.server.write({ id, result });
  }

  close(): Promise<void> {
    return this.server.close();
  }

  private told(line: string): void {
    const message = parsed(line);

    if (!message) {
      log("codex: a line that is not a message was skipped");
    } else if (message.method === undefined) {
      this.answered(message);
    } else if (message.id === undefined) {
      this.noticed(message.method, message.params);
    } else if (!this.asked?.(message.id, message.method, message.params)) {
      this.refuse(message.id, message.method);
    }
  }

  private answered({ id, result, error }: Frame): void {
    const waiting = id === undefined ? undefined : this.waiting.get(id);

    if (id === undefined || !waiting) {
      log("codex: an answer to no request was skipped");

      return;
    }

    this.waiting.delete(id);

    if (error) {
      waiting.reject(new RequestError("agent", error.message));
    } else {
      waiting.resolve(result);
    }
  }

  private refuse(id: FrameId, method: string): void {
    log(`codex: the request ${method} is not handled and was refused`);

    this.server.write({
      id,
      error: { code: NOT_HANDLED, message: `Harness does not handle ${method}.` },
    });
  }

  private ended(reason: string): void {
    this.lost = reason;

    for (const { reject } of this.waiting.values()) {
      reject(new RequestError("agent", reason));
    }

    this.waiting.clear();
  }
}
