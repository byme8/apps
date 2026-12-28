import type { Browser } from "../../../web/node_modules/@playwright/test";
import type { Change } from "../../../web/src/link/types";
import { next, said, whole } from "../../../web/test/fixtures";
import { openPage } from "../app";
import { framesIn } from "../support/pages/shown";
import { serveBatch } from "../stub";
import { same } from "../support/threads";

type Watched = Window & { again: string[] };

const PAGES_AT_ONCE = 6;
const SAVES = 140;
const SHORTEST_MS = 30;
const LONGER_BY_MS = 60;
const SLOWEST_ANSWER_MS = 30;
const QUIET_MS = 500;
const PAGE = '<body style="height: 4000px">';

function watchFrames(): void {
  const watched = window as unknown as Watched;
  const known = new Set<string>();

  watched.again = [];

  new MutationObserver((records) => {
    for (const node of records.flatMap(({ addedNodes }) => [...addedNodes])) {
      if (node instanceof HTMLIFrameElement) {
        const [address = ""] = (node.getAttribute("src") ?? "").split("#", 1);

        if (known.has(address)) {
          watched.again.push(address);
        }

        known.add(address);
      }
    }
  }).observe(document, { childList: true, subtree: true });
}

function version(at: number): Change {
  const view = { kind: "document", address: `/page/still?${at}`, note: null } as const;

  return { kind: "large", large: { number: 7, thread: 1, title: "A page", path: "/a.html", view } };
}

async function saved(browser: Browser): Promise<string[]> {
  const batch = whole(1, { rows: [said("A page")] });
  const stub = await serveBatch(batch, "", { pages: { still: PAGE } });
  const { page, faults, close } = await openPage(browser, stub, { before: watchFrames });

  await page.route("**/page/**", async (route) => {
    await Bun.sleep(Math.random() * SLOWEST_ANSWER_MS);
    await route.continue().catch(() => undefined);
  });

  stub.send(next(2, version(1)));
  await framesIn(page, "large").hover();
  await page.waitForTimeout(QUIET_MS);
  await page.mouse.wheel(0, 300);
  await page.waitForTimeout(QUIET_MS);

  for (let at = 2; at <= SAVES; at += 1) {
    stub.send(next(at + 1, version(at)));
    await Bun.sleep(SHORTEST_MS + Math.random() * LONGER_BY_MS);
  }

  await page.waitForTimeout(QUIET_MS);

  const again = await page.evaluate(() => (window as unknown as Watched).again);
  const left = await framesIn(page, "large").count();
  const others = faults.filter((fault) => !fault.startsWith("/page/still"));

  await page.unrouteAll({ behavior: "ignoreErrors" });
  await close();
  await stub.stop();

  return [
    ...others,
    ...same("the versions that were shown before they were loaded", again, []),
    ...same("the frames that are left", left, 1),
  ];
}

export async function check(browser: Browser): Promise<string[]> {
  const all = Array.from({ length: PAGES_AT_ONCE }, () => saved(browser));

  return (await Promise.all(all)).flat();
}
