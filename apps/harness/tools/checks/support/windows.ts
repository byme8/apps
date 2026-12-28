import type { Browser } from "../../../web/node_modules/@playwright/test";
import { type App, openPage } from "../app";

const SIZES = { settings: { width: 760, height: 560 }, console: { width: 460, height: 800 } };

export type Further = keyof typeof SIZES;

export async function pageOf(browser: Browser, app: App, name: Further) {
  const start = `open ${name} `;
  const address = (await app.heard(start)).slice(start.length);

  return openPage(browser, { address }, SIZES[name]);
}
