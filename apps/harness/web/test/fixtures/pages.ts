import type { Change, Row, View } from "../../src/link/types";
import { said, tool } from "../scenes";

const URL = "http://localhost:4173/";
const ADDRESS = "/page/still";

function large(view: View, path: string | null = null): Change[] {
  return [{ kind: "large", large: { number: 1, thread: 1, title: "A page", path, view } }];
}

const WRITTEN: Row = tool("Write out/build.html", "done", {
  tool: "edit",
  opens: "/list/out/build.html",
});

const REPLY = [
  "The page is in `out/build.html`, and the older one in [the last report](old/report.html).",
  "It was made from the times in /tmp/times/index.html, and the server runs at",
  "`http://localhost:4173/`.",
].join(" ");

const LOST: Row = {
  kind: "page",
  title: "Build time",
  height: 200,
  address: null,
  source: "/list/out/build.html",
};

const NAMED: Change[] = [
  { kind: "entry", entry: { key: 3, row: WRITTEN } },
  { kind: "entry", entry: { key: 4, row: said(REPLY) } },
  { kind: "entry", entry: { key: 5, row: LOST } },
  { kind: "order", keys: [1, 2, 3, 4, 5] },
];

export const PAGES: Record<string, Change[]> = {
  named: NAMED,
  waiting: large({ kind: "waiting", text: "Waiting for localhost:4173" }),
  document: large({ kind: "document", address: ADDRESS, note: null }, "/list/chart.html"),
  changed: large({
    kind: "document",
    address: ADDRESS,
    note: "Changed since it was shown",
  }),
  site: large({ kind: "site", url: URL, address: ADDRESS }),
  refused: large({ kind: "refused", text: "localhost:4173 does not answer", url: URL }),
  gone: large({ kind: "refused", text: "This page is no longer on disk", url: null }),
};
