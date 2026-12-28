import { mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { cargo, commandArgs } from "../../../tools/app-config";
import { type Browser, type Frame, type Page, webkit } from "../web/node_modules/@playwright/test";
import type { Batch, Change } from "../web/src/link/types";
import { config } from "./cargo-args";
import {
  type App,
  inApp,
  type Look,
  type Opened,
  openPage,
  say,
  type Start,
  untilIdle,
} from "./checks/app";
import { serveBatch } from "./checks/stub";
import { type Further, pageOf } from "./checks/support/windows";

type Shown = { prompt: string; shows: string[] };
type Played = { play: (page: Page, folder: string, app: App) => Promise<void> };
type Fixture = { batch: Batch };
type Keep = (opened: Opened) => Promise<string>;
type Own = { take: (browser: Browser, keep: Keep) => Promise<string> };

export type Scene = {
  name: string;
  appearance: "light" | "dark";
  start?: Start;
  look?: Look;
  moves?: boolean;
  window?: Further;
  inWindow?: (page: Page) => Promise<void>;
} & (Shown | Played | Fixture | Own);

const FOLDER = "/tmp/harness-web-demo";
const SCENES = join(config.root, "tools", "scenes");
const OF_FIXTURES = join(tmpdir(), "harness-web-fixtures");
const PICTURES = join(config.root, "snapshots", process.platform);
const VIEW = { width: 1000, height: 800, scale: 2 };
const LONGEST_WAIT_MS = 30_000;
const LOOK_AGAIN_MS = 200;
const SAME_LOOKS = 3;

async function allScenes(): Promise<Scene[]> {
  const files = [...new Bun.Glob("**/*.ts").scanSync(SCENES)].sort();
  const read = files.map((file) => import(join(SCENES, file)) as Promise<{ scenes: Scene[] }>);

  return (await Promise.all(read)).flatMap(({ scenes }) => scenes);
}

async function isInReply(frame: Frame, page: Page): Promise<boolean> {
  if (frame.parentFrame() !== page.mainFrame()) {
    return false;
  }

  const element = await frame.frameElement();

  return element.evaluate((node) => (node as Element).closest("[data-entry]") !== null);
}

async function untilMeasured(page: Page): Promise<void> {
  for (const frame of page.frames()) {
    await frame.waitForLoadState("load");

    if (await isInReply(frame, page)) {
      await frame.waitForFunction(
        () => Math.abs(document.documentElement.offsetHeight - window.innerHeight) <= 1,
      );
    }
  }
}

async function stillPicture(page: Page): Promise<Buffer> {
  const end = Date.now() + LONGEST_WAIT_MS;
  let last = await page.screenshot();
  let same = 1;

  while (same < SAME_LOOKS) {
    if (Date.now() > end) {
      throw new Error("the picture never came to rest");
    }

    await Bun.sleep(LOOK_AGAIN_MS);

    const next = await page.screenshot();

    same = next.equals(last) ? same + 1 : 1;
    last = next;
  }

  return last;
}

async function calmPicture(page: Page): Promise<Buffer> {
  await Bun.sleep(LOOK_AGAIN_MS * SAME_LOOKS);

  return page.screenshot({ animations: "disabled" });
}

async function play(page: Page, scene: Scene, app: App): Promise<void> {
  if ("play" in scene) {
    await scene.play(page, FOLDER, app);
  } else if ("prompt" in scene) {
    await say(page, scene.prompt);

    for (const words of scene.shows) {
      await untilIdle(page, words);
    }
  }
}

async function keep({ page, faults, close }: Opened, scene: Scene): Promise<string> {
  const file = join("batch" in scene ? OF_FIXTURES : PICTURES, `${scene.name}.png`);

  try {
    await untilMeasured(page);

    const picture = scene.moves ? await calmPicture(page) : await stillPicture(page);

    if (faults.length > 0) {
      throw new Error(faults.join("\n"));
    }

    await Bun.write(file, picture);
  } finally {
    await close();
  }

  return file;
}

async function takeFixture(browser: Browser, scene: Scene & Fixture): Promise<string> {
  const { appearance, batch, window } = scene;

  const changes = batch.changes.map((change): Change => {
    return change.kind === "appearance" ? { kind: "appearance", appearance } : change;
  });

  const stub = await serveBatch({ ...batch, changes }, window && `${window}.html`);

  try {
    return await keep(await openPage(browser, stub, { ...VIEW, ...scene.look }), scene);
  } finally {
    await stub.stop();
  }
}

async function takePlayed(browser: Browser, scene: Scene): Promise<string> {
  const { appearance, start, look, window } = scene;

  mkdirSync(FOLDER, { recursive: true });

  return inApp({ folder: FOLDER, ...start, appearance }, async (app) => {
    const main = await openPage(browser, app, { ...VIEW, ...look });

    main.page.setDefaultTimeout(LONGEST_WAIT_MS);

    try {
      await play(main.page, scene, app);

      if (!window) {
        return await keep(main, scene);
      }

      const further = await pageOf(browser, app, window);

      await scene.inWindow?.(further.page);

      return await keep(further, scene);
    } finally {
      await main.close();
    }
  });
}

function take(browser: Browser, scene: Scene): Promise<string> {
  if ("take" in scene) {
    return scene.take(browser, (opened) => keep(opened, scene));
  }

  return "batch" in scene ? takeFixture(browser, scene) : takePlayed(browser, scene);
}

async function takeAll(scenes: Scene[]): Promise<number> {
  const browser = await webkit.launch();
  let result = 0;

  try {
    for (const scene of scenes) {
      try {
        console.log(`taken  ${await take(browser, scene)}`);
      } catch (error) {
        console.error(`FAIL  ${scene.name}: ${error instanceof Error ? error.message : error}`);
        result = 1;
      }
    }
  } finally {
    await browser.close();
  }

  return result;
}

export async function takeSnapshots(wanted: string[]): Promise<number> {
  const scenes = await allScenes();
  const unknown = wanted.filter((name) => !scenes.some((scene) => scene.name === name));

  if (unknown.length > 0) {
    const known = scenes.map(({ name }) => name).join(", ");

    console.error(`no scene named ${unknown.join(", ")}; scenes: ${known}`);

    return 2;
  }

  const built = cargo(config, commandArgs(config).snapshot);

  if (built.exitCode !== 0) {
    return built.exitCode ?? 1;
  }

  return takeAll(scenes.filter(({ name }) => wanted.length === 0 || wanted.includes(name)));
}
