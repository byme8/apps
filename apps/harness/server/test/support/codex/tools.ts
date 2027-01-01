import { type OutgoingHttpHeaders, request } from "node:http";

import type { HarnessCall, LookUp } from "../../../src/protocol";
import type { CodexRoom } from "./room";

export type Way = { url: string; headers: Record<string, string> };
type Settings = { url: string; http_headers: Record<string, string> };
type Started = { config: { mcp_servers: Record<string, Settings> } };

export type Told = {
  tools?: { name: string; description: string; inputSchema: unknown; annotations: unknown }[];
  content?: { type: string; text: string }[];
  isError?: boolean;
};

export type Posted = {
  status: number;
  body: { result?: Told; error?: { code: number; message: string } };
};

type More = {
  method?: string;
  headers?: OutgoingHttpHeaders;
  body?: string | Buffer;
  signal?: AbortSignal;
};

const ACCEPT = "application/json, text/event-stream";
const CALLED = { text: "Done.", failed: false };

export function waysIn(params: Record<string, unknown> | undefined): Record<string, Way> {
  const { mcp_servers: servers } = (params as Started).config;

  const ways = Object.entries(servers).map(([name, { url, http_headers: headers }]) => {
    return [name, { url, headers }];
  });

  return Object.fromEntries(ways);
}

export function wayTo(room: CodexRoom, server = "harness", at = 0): Way {
  const way = waysIn(room.codex.requests("thread/start")[at])[server];

  if (!way) {
    throw new Error(`Codex was not given the server ${server}.`);
  }

  return way;
}

export function post({ url, headers }: Way, more: More = {}): Promise<Posted> {
  const all = { "Content-Type": "application/json", Accept: ACCEPT, ...headers, ...more.headers };

  return new Promise((resolve, reject) => {
    const { method = "POST", signal } = more;
    const given = { method, headers: all, ...(signal ? { signal } : {}) };

    const asked = request(url, given, (response) => {
      let text = "";

      response.setEncoding("utf8").on("data", (part: string) => {
        text += part;
      });

      response.on("end", () => {
        const body = text.startsWith("{") ? (JSON.parse(text) as Posted["body"]) : {};

        resolve({ status: response.statusCode ?? 0, body });
      });
    });

    asked.on("error", reject);
    asked.end(more.body);
  });
}

export function rpc(
  way: Way,
  method: string,
  { params = {}, signal }: { params?: object; signal?: AbortSignal | undefined } = {},
): Promise<Posted> {
  const body = JSON.stringify({ jsonrpc: "2.0", id: 1, method, params });

  return post(way, { body, ...(signal ? { signal } : {}) });
}

type Use = { name: string; arguments: object; _meta?: object | undefined };

export function useTool(way: Way, use: Use, signal?: AbortSignal): Promise<Posted> {
  return rpc(way, "tools/call", { params: use, signal });
}

export async function answerCall(
  room: CodexRoom,
  thread: number,
  answer: object = CALLED,
): Promise<HarnessCall> {
  const heard = await room.client.next(thread, "harnessCall");
  const { call, what } = heard.data as { call: number; what: HarnessCall };

  await room.client.call("called", { thread, call, ...answer });

  return what;
}

export async function answerLookUp(room: CodexRoom, text: string): Promise<LookUp> {
  const { lookup, what } = await room.next("lookUp");

  await room.call("found", { lookup, text });

  return what;
}
