import { join } from "node:path";

import type { Browser, FrameLocator, Page } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import { type App, say, untilIdle } from "../app";
import { type Case, playAll } from "../support/cases";
import { CONNECTED, openDoor } from "../support/pages/door";
import { framesIn } from "../support/pages/shown";
import { messageOf, same, until } from "../support/threads";

type Served = { port: number; asked: string[]; stop: () => void; rules: Rules };
type Rules = { headers: Record<string, string>; status: number; waits: number };

const OUTSIDE = "open outside ";
const HOSTILE = join(config.root, "tests", "embedding", "site.html");
const AWAY = ["itself", "parent", "top", "link", "aside", "above", "open", "form", "refresh"];

const PAGE = `<h1>A shop</h1><p id="kept"></p><script>
  localStorage.count = Number(localStorage.count ?? 0) + 1;
  kept.textContent = \`\${origin} \${localStorage.count}\`;
</script>`;

function serve(html = PAGE, hostname = "localhost"): Served {
  const asked: string[] = [];
  const rules: Rules = { headers: {}, status: 200, waits: 0 };

  const server = Bun.serve({
    port: 0,
    hostname,
    fetch: async ({ url }) => {
      asked.push(new URL(url).pathname);
      await Bun.sleep(rules.waits);

      const headers = { "Content-Type": "text/html", ...rules.headers };

      return new Response(html, { status: rules.status, headers });
    },
  });

  return { port: server.port ?? 0, asked, rules, stop: () => void server.stop(true) };
}

function siteIn(page: Page): FrameLocator {
  return framesIn(page, "large").contentFrame().locator("iframe").contentFrame();
}

async function openSite(page: Page, name: string | RegExp = "the site"): Promise<void> {
  await page.getByTestId("conversation").getByRole("link", { name }).last().click();
}

async function ask(page: Page): Promise<void> {
  await say(page, "site");
  await untilIdle(page, "yourself.");
}

function shown(host: string): Case {
  const site = serve(PAGE, host === "[::1]" ? "::1" : "127.0.0.1");
  const url = `http://${host}:${site.port}/`;

  return {
    name: `a site at ${host}`,
    start: { env: { HARNESS_FAKE_SITE: url } },
    play: async (page) => {
      await ask(page);
      await openSite(page, url);

      await siteIn(page)
        .getByText(`${url.slice(0, -1)} 1`)
        .waitFor();

      const heading = await page.getByRole("heading", { name: url }).count();

      await page.getByRole("button", { name: "Reload" }).click();

      await siteIn(page)
        .getByText(`${url.slice(0, -1)} 2`)
        .waitFor();

      await page.getByRole("button", { name: "Back to conversation" }).click();
      await framesIn(page, "large").waitFor({ state: "detached" });
      site.stop();

      return same("the address above the site", heading, 1);
    },
  };
}

async function refusing(page: Page, app: App, site: Served): Promise<string[]> {
  const name = `localhost:${site.port}`;
  const refused = page.getByText(`${name} does not allow itself to be shown here`);
  const reload = page.getByRole("button", { name: "Reload" });

  site.rules.headers = { "X-Frame-Options": "DENY" };
  await ask(page);
  await openSite(page);
  await refused.waitFor();
  await page.getByRole("button", { name: "Open in browser" }).click();

  const outside = (await app.hear(OUTSIDE)).trim();

  site.rules.headers = { "Content-Security-Policy": "frame-ancestors 'self'" };
  await reload.click();
  await refused.waitFor();
  site.rules.headers = {};
  site.rules.waits = 1_500;
  await reload.click();
  await page.getByText(`Waiting for ${name}`).waitFor();
  await siteIn(page).getByRole("heading", { name: "A shop" }).waitFor();
  site.rules.waits = 0;
  site.rules.status = 302;
  site.rules.headers = { Location: "http://example.com/elsewhere" };
  await reload.click();
  await page.getByText(`${name} leads to example.com, which is not a local site`).waitFor();
  site.stop();
  await reload.click();
  await page.getByText(`${name} does not answer`).waitFor();

  const buttons = await page.getByRole("button", { name: "Open in browser" }).count();

  return [
    ...same("what was opened outside", outside, `http://${name}/`),
    ...same("the ways to the browser when nobody answers", buttons, 1),
  ];
}

function refuses(): Case {
  const site = serve();

  return {
    name: "a site that refuses",
    start: { env: { HARNESS_FAKE_SITE: `http://localhost:${site.port}/` } },
    play: (page, app) => refusing(page, app, site),
  };
}

async function hostile(way: string): Promise<Case> {
  const door = await openDoor();
  const text = await Bun.file(HOSTILE).text();
  const site = serve(text.replace("AWAY", `http://[::ffff:127.0.0.1]:${door.port}`));

  return {
    name: `a site that leads away by ${way}`,
    start: { env: { HARNESS_FAKE_SITE: `http://localhost:${site.port}/?${way}` } },
    play: async (page) => {
      const home = page.url();

      await ask(page);
      await openSite(page);
      await until(() => site.asked.length > 1, "the site is asked for");
      await page.waitForTimeout(1_500);
      site.stop();
      door.close();

      const asked = door.came.filter((came) => came !== CONNECTED);

      return [
        ...same("who asked at the door", asked, []),
        ...same("the address of the window", page.url(), home),
        ...same("the message box", await messageOf(page).inputValue(), ""),
      ];
    },
  };
}

export async function check(browser: Browser): Promise<string[]> {
  const hosts = ["localhost", "127.0.0.1", "[::1]"].map(shown);
  const away = await Promise.all([...AWAY, "messages"].map(hostile));

  return playAll(browser, [...hosts, refuses(), ...away]);
}
