import { join } from "node:path";

import type { Batch, Intent, Row } from "../../web/src/link/types";
import { next, said, whole } from "../../web/test/fixtures";
import { config } from "../cargo-args";

const DIST = join(config.root, "web", "dist");
const SCRIPTS = join(config.root, "src", "pages", "script");
const LINK = "/link";
const WORDS = 37;
const LONGEST = 60;

const PAGES: Record<string, string> = {
  opens:
    '<div id="box" style="height: 0; transition: height 600ms">A box</div>' +
    '<script>setTimeout(() => { box.style.height = "600px"; }, 500);</script>',
  fills: '<div style="height: 100vh">As high as its frame</div><p>and more</p>',
  still: '<div style="height: 200px">A page</div>',
  leaves: '<script>setTimeout(() => { location.href = "/page/still"; }, 300);</script>',
};

export type Shown = { rows: number; pages: number[]; page: keyof typeof PAGES };

function rowOf(key: number, { pages, page }: Shown): Row {
  if (pages.includes(key)) {
    const address = `/page/${page}`;

    return { kind: "page", title: "A page", height: 240, address, source: null };
  }

  const text = `row ${key} `.repeat(5 + ((key * WORDS) % LONGEST));

  return said(text, key % 2 ? "agent" : "user");
}

function first(shown: Shown): Batch {
  const rows = Array.from({ length: shown.rows }, (_, at) => rowOf(at + 1, shown));

  return whole(1, { rows }, []);
}

function more(number: number, shown: Shown): Batch {
  const key = shown.rows + number - 1;
  const keys = Array.from({ length: key }, (_, at) => at + 1);
  const entry = { key, row: rowOf(key, shown) };

  return next(number, { kind: "entry", entry }, { kind: "order", keys });
}

async function dress(
  pages: Record<string, string>,
  asked: string[],
): Promise<(page: string) => string> {
  const built = await Bun.build({
    entrypoints: [join(SCRIPTS, "page.ts")],
    target: "browser",
    format: "iife",
  });

  const script = await built.outputs[0]?.text();
  const style = await Bun.file(join(SCRIPTS, "page.css")).text();

  return (page) => {
    asked.push(`/page/${page}`);

    return `<!doctype html><style>${style}</style><script>${script}</script>${pages[page] ?? ""}`;
  };
}

function answer(pathname: string, dressed: (page: string) => string): Response {
  if (pathname.startsWith("/page/")) {
    const headers = { "Content-Type": "text/html; charset=utf-8" };

    return new Response(dressed(pathname.slice("/page/".length)), { headers });
  }

  return new Response(Bun.file(join(DIST, pathname === "/" ? "index.html" : pathname)));
}

type Socket = Bun.ServerWebSocket<undefined>;

function greet(socket: Socket, sockets: Socket[], batch: Batch): void {
  sockets.push(socket);
  socket.send(JSON.stringify(batch));
}

type Around = { pages?: Record<string, string>; hear?: (intent: Intent) => void };

export async function serveBatch(batch: Batch, document = "", { pages, hear }: Around = {}) {
  const asked: string[] = [];
  const dressed = await dress(pages ?? PAGES, asked);
  const sockets: Socket[] = [];
  const heard: unknown[] = [];

  const server = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    fetch: (request, self) => {
      const { pathname } = new URL(request.url);

      if (pathname === LINK && self.upgrade(request, { data: undefined })) {
        return undefined;
      }

      return answer(pathname, dressed);
    },
    websocket: {
      open: (socket) => greet(socket, sockets, batch),
      message: (_, told) => {
        const intent = JSON.parse(String(told)) as Intent;

        heard.push(intent);
        hear?.(intent);
      },
    },
  });

  const own = `127.0.0.1:${server.port}`;

  return {
    address: `http://${own}/${document}?link=ws://${own}${LINK}`,
    heard,
    asked,
    send: (one: Batch) => sockets.forEach((socket) => socket.send(JSON.stringify(one))),
    stop: () => server.stop(true),
  };
}

export async function startStub(shown: Shown) {
  const { send, ...stub } = await serveBatch(first(shown));
  let number = 1;

  const addRow = (): void => {
    number += 1;
    send(more(number, shown));
  };

  return { ...stub, addRow };
}
