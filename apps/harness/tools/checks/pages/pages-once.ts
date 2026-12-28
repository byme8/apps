import type { Browser } from "../../../web/node_modules/@playwright/test";
import type { Change, Row } from "../../../web/src/link/types";
import { next, said, whole } from "../../../web/test/fixtures";
import { openPage } from "../app";
import { serveBatch } from "../stub";
import { expected } from "../support/pages/stage";

type Arrival = { name: string; rows: number; together: ("page" | "text")[] };

const AT_REST_MS = 700;
const PAGE = '<div style="height: 200px">A page</div>';

const ARRIVALS: Arrival[] = [
  { name: "a page alone", rows: 3, together: ["page"] },
  { name: "a page with the next row", rows: 3, together: ["page", "text"] },
  { name: "a page between rows", rows: 3, together: ["text", "page", "text", "text"] },
  { name: "two pages with rows", rows: 3, together: ["page", "text", "page", "text"] },
  { name: "a page in a long thread", rows: 40, together: ["page", "text", "text"] },
  { name: "pages in a long thread", rows: 40, together: ["text", "page", "page", "text"] },
];

function textRow(key: number): Row {
  return said(`row ${key} `.repeat(10), key % 2 ? "agent" : "user");
}

function pageRow(key: number): Row {
  return { kind: "page", title: "A page", height: 240, address: `/page/${key}`, source: null };
}

async function arrived(browser: Browser, { name, rows, together }: Arrival): Promise<string[]> {
  const first = Array.from({ length: rows }, (_, at) => textRow(at + 1));
  const added = together.map((kind, at) => ({ kind, key: rows + at + 1 }));
  const wanted = added.filter(({ kind }) => kind === "page").map(({ key }) => `/page/${key}`);
  const documents = Object.fromEntries(added.map(({ key }) => [String(key), PAGE]));
  const stub = await serveBatch(whole(1, { rows: first }), "", { pages: documents });
  const { page, faults, close } = await openPage(browser, stub);

  const changes = added.map(({ kind, key }): Change => {
    return { kind: "entry", entry: { key, row: kind === "page" ? pageRow(key) : textRow(key) } };
  });

  const keys = Array.from({ length: rows + together.length }, (_, at) => at + 1);

  await page.waitForTimeout(AT_REST_MS);
  stub.send(next(2, ...changes, { kind: "order", keys }));

  await page
    .locator("iframe")
    .nth(wanted.length - 1)
    .waitFor();

  await page.waitForTimeout(AT_REST_MS);

  const loaded = stub.asked.sort();

  await close();
  await stub.stop();

  return [...faults, ...expected("pages asked for", loaded, wanted)].map(
    (fault) => `${name}: ${fault}`,
  );
}

export async function check(browser: Browser): Promise<string[]> {
  return (await Promise.all(ARRIVALS.map((one) => arrived(browser, one)))).flat();
}
