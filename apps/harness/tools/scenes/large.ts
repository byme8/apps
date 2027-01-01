import { appendFileSync } from "node:fs";
import { join } from "node:path";

import type { Page } from "../../web/node_modules/@playwright/test";
import { say, untilIdle } from "../checks/app";
import { framesIn } from "../checks/support/pages/shown";
import { ENTRIES, LARGE } from "../pictures/subjects";
import type { Scene } from "../snapshots";

const PORT = 47_173;
const URL_OF_SITE = `http://localhost:${PORT}/`;
const SITE = { env: { HARNESS_FAKE_SITE: URL_OF_SITE } };
const SMALLEST = { width: 480, height: 360 };
const SHORT = { width: 1000, height: 360 };
const CHANGED = "Changed since it was shown";
const REFUSED = "localhost:47173 does not allow itself to be shown here";

const GOODS = ["Lamp", "Chair", "Table", "Shelf", "Rug", "Clock"];
const CARDS = GOODS.map((name) => `<article>${name}</article>`).join("");

const HTML = `<!doctype html><title>Shop</title>
  <style>
    body { margin: 0; font: 16px system-ui; background: #f6f4ef; color: #223; }
    header { padding: 18px 28px; background: #2f5d50; color: #fff; font-weight: 600; }
    main { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; padding: 28px; }
    article { padding: 60px 16px 16px; border-radius: 10px; background: #fff; }
  </style>
  <header>A shop that runs on this machine</header>
  <main>${CARDS}</main>`;

let running: ReturnType<typeof Bun.serve> | undefined;

function serveSite(): void {
  running ??= Bun.serve({
    port: PORT,
    hostname: "127.0.0.1",
    fetch: ({ url }) => {
      const isRefused = new URL(url).pathname === "/refused";

      const headers = {
        "Content-Type": "text/html",
        ...(isRefused && { "X-Frame-Options": "DENY" }),
      };

      return new Response(HTML, { headers });
    },
  });

  running.unref();
}

async function openPageFile(page: Page): Promise<void> {
  await say(page, "page-file");
  await untilIdle(page, "for bars in another colour");
  await page.getByRole("button", { name: "Open large" }).click();
  await framesIn(page, "large").contentFrame().getByText("crate-40").waitFor();
  await page.mouse.move(0, 0);
}

async function zoomPageFile(page: Page): Promise<void> {
  await openPageFile(page);
  await page.getByRole("button", { name: "Zoom in" }).click({ clickCount: 3 });
  await page.getByText("200%").waitFor();
  await page.mouse.move(0, 0);
}

async function change(page: Page, folder: string): Promise<void> {
  await openPageFile(page);
  appendFileSync(join(folder, "page-demo", "build.css"), ".bar { background: var(--success) }\n");
  await page.getByText(CHANGED).waitFor();
  await page.mouse.move(0, 0);
}

async function openSite(page: Page): Promise<void> {
  await say(page, "site");
  await untilIdle(page, "yourself.");
  await page.getByRole("link", { name: "the site" }).click();
}

async function showSite(page: Page): Promise<void> {
  await openSite(page);

  const wrapper = page.locator("iframe").contentFrame();

  await wrapper.locator("iframe").contentFrame().getByText("Clock").waitFor();
}

async function zoomSite(page: Page): Promise<void> {
  await showSite(page);
  await page.getByRole("button", { name: "Zoom in" }).click({ clickCount: 2 });
  await page.getByText("150%").waitFor();
  await page.mouse.move(0, 0);
}

async function refuseSite(page: Page): Promise<void> {
  await openSite(page);
  await page.getByText(REFUSED).waitFor();
}

const refused = { prepare: serveSite, env: { HARNESS_FAKE_SITE: `${URL_OF_SITE}refused` } };

export const scenes: Scene[] = [
  {
    name: "page-file",
    prompt: "page-file",
    appearance: "light",
    subject: [ENTRIES],
    shows: ["in another colour"],
  },
  { name: "page-large", appearance: "light", subject: [LARGE], play: openPageFile },
  { name: "page-large-dark", appearance: "dark", subject: [LARGE], play: openPageFile },
  {
    name: "page-large-smallest",
    appearance: "light",
    look: SMALLEST,
    subject: [LARGE],
    play: openPageFile,
  },
  { name: "page-large-zoomed", appearance: "light", subject: [LARGE], play: zoomPageFile },
  { name: "page-large-changed", appearance: "light", subject: [LARGE], play: change },
  {
    name: "site",
    appearance: "light",
    start: { ...SITE, prepare: serveSite },
    subject: [LARGE],
    play: showSite,
  },
  {
    name: "site-zoomed",
    appearance: "light",
    start: { ...SITE, prepare: serveSite },
    subject: [LARGE],
    play: zoomSite,
  },
  {
    name: "site-refused",
    appearance: "light",
    start: refused,
    look: SHORT,
    subject: [LARGE],
    play: refuseSite,
  },
  {
    name: "site-refused-dark",
    appearance: "dark",
    start: refused,
    look: SHORT,
    subject: [LARGE],
    play: refuseSite,
  },
];
