import type { IncomingHttpHeaders, IncomingMessage } from "node:http";

const MAX_BODY_BYTES = 32 * 1024 * 1024;
const BEARER = "Bearer ";

export type Refusal = 400 | 401 | 403 | 404 | 405 | 413;

export class Refused extends Error {
  constructor(readonly status: Refusal) {
    super(`refused with ${status}`);
  }
}

export function requireLocal({ host, origin }: IncomingHttpHeaders, address: string): void {
  if (host !== address || origin !== undefined) {
    throw new Refused(403);
  }
}

export function secretIn({ authorization = "" }: IncomingHttpHeaders): string {
  return authorization.startsWith(BEARER) ? authorization.slice(BEARER.length) : "";
}

export function headersWith(secret: string): Record<string, string> {
  return { Authorization: `${BEARER}${secret}` };
}

export async function bodyOf(request: IncomingMessage): Promise<unknown> {
  const parts: Buffer[] = [];
  let size = 0;

  for await (const part of request as AsyncIterable<Buffer>) {
    size += part.length;

    if (size > MAX_BODY_BYTES) {
      throw new Refused(413);
    }

    parts.push(part);
  }

  try {
    return JSON.parse(Buffer.concat(parts).toString("utf8"));
  } catch {
    throw new Refused(400);
  }
}
