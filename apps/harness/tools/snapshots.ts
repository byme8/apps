import { cpSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

import { cargo, commandArgs } from "../../../tools/app-config";
import { type Browser, type Page, webkit } from "../web/node_modules/@playwright/test";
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
import { keepPicture } from "./pictures/keeping";
import { calmPicture, stillPicture, untilMeasured } from "./pictures/looking";
import { endWhereAlmostThere } from "./pictures/scrolling";
import type { Subject } from "./pictures/subjects";

type Shown = { prompt: string; shows: string[] };
type Played = { play: (page: Page, folder: string, app: App) => Promise<void> };
type Fixture = { batch: Batch };
type Keep = (opened: Opened) => Promise<string>;
type Own = { take: (browser: Browser, keep: Keep) => Promise<string> };

export type Scene = {
  name: string;
  appearance: "light" | "dark";
  subject: Subject;
  start?: Start;
  look?: Look;
  moves?: boolean;
  window?: Further;
  inWindow?: (page: Page) => Promise<void>;
} & (Shown | Played | Fixture | Own);

const FOLDER = "/tmp/harness-web-demo";
const SCENES = join(config.root, "tools", "scenes");
const OF_FIXTURES = join(tmpdir(), "harness-fixtures");
const PICTURES = join(config.root, "snapshots", process.platform);
const VIEW = { width: 1000, height: 800, scale: 2 };
const LONGEST_WAIT_MS = 30_000;

const ONE_TIME = [
  "main time { font-size: 0 !important; }",
  'main time::before { content: "12:34"; font-size: var(--text-small); }',
].join("\n");

async function allScenes(): Promise<Scene[]> {
  const files = [...new Bun.Glob("**/*.ts").scanSync(SCENES)].sort();
  const read = files.map((file) => import(join(SCENES, file)) as Promise<{ scenes: Scene[] }>);

  return (await Promise.all(read)).flatMap(({ scenes }) => scenes);
}

function faultsOf(scenes: Scene[], chosen: Scene[]): string[] {
  const names = scenes.map(({ name }) => name);
  const twice = names.filter((name, at) => names.indexOf(name) !== at);
  const bare = chosen.filter(({ subject }) => !subject).map(({ name }) => name);

  return [
    ...twice.map((name) => `two scenes are named ${name}`),
    ...bare.map((name) => `the scene ${name} names no subject; a whole window is "window"`),
  ];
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

async function keep(browser: Browser, opened: Opened, scene: Scene): Promise<string> {
  const { page, faults, close } = opened;
  const { subject } = scene;
  const file = join("batch" in scene ? OF_FIXTURES : PICTURES, `${scene.name}.png`);

  try {
    await page.addStyleTag({ content: ONE_TIME });
    await untilMeasured(page);
    await endWhereAlmostThere(page);

    const picture = await (scene.moves ? calmPicture : stillPicture)(page, subject);

    if (faults.length > 0) {
      throw new Error(faults.join("\n"));
    }

    return `${(await keepPicture(browser, file, picture)).padEnd(7)}  ${file}`;
  } finally {
    await close();
  }
}

async function takeFixture(browser: Browser, scene: Scene & Fixture): Promise<string> {
  const { appearance, batch, window } = scene;

  const changes = batch.changes.map((change): Change => {
    return change.kind === "appearance" ? { kind: "appearance", appearance } : change;
  });

  const stub = await serveBatch({ ...batch, changes }, window && `${window}.html`);

  try {
    const opened = await openPage(browser, stub, { ...VIEW, ...scene.look });

    return await keep(browser, opened, scene);
  } finally {
    await stub.stop();
  }
}

async function takePlayed(browser: Browser, scene: Scene): Promise<string> {
  const { appearance, start, look, window } = scene;

  rmSync(FOLDER, { recursive: true, force: true });
  mkdirSync(FOLDER, { recursive: true });

  return inApp({ folder: FOLDER, ...start, appearance }, async (app) => {
    const main = await openPage(browser, app, { ...VIEW, ...look });

    main.page.setDefaultTimeout(LONGEST_WAIT_MS);

    try {
      await play(main.page, scene, app);

      if (!window) {
        return await keep(browser, main, scene);
      }

      const further = await pageOf(browser, app, window);

      await scene.inWindow?.(further.page);

      return await keep(browser, further, scene);
    } finally {
      await main.close();
    }
  });
}

function take(browser: Browser, scene: Scene): Promise<string> {
  if ("take" in scene) {
    return scene.take(browser, (opened) => keep(browser, opened, scene));
  }

  return "batch" in scene ? takeFixture(browser, scene) : takePlayed(browser, scene);
}

async function takeAll(scenes: Scene[]): Promise<number> {
  const browser = await webkit.launch();
  let result = 0;

  try {
    for (const scene of scenes) {
      try {
        console.log(await take(browser, scene));
      } catch (error) {
        console.error(`FAIL     ${scene.name}: ${error instanceof Error ? error.message : error}`);
        result = 1;
      }
    }
  } finally {
    await browser.close();
  }

  return result;
}

async function withOwnProgram(run: () => Promise<number>): Promise<number> {
  const folder = mkdtempSync(join(tmpdir(), "harness-snapshots-"));
  const own = join(folder, basename(config.exe));

  cpSync(config.exe, own);
  config.exe = own;

  try {
    return await run();
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

export async function takeSnapshots(wanted: string[]): Promise<number> {
  const scenes = await allScenes();
  const chosen = scenes.filter(({ name }) => wanted.length === 0 || wanted.includes(name));
  const faults = faultsOf(scenes, chosen);

  if (faults.length > 0) {
    console.error(faults.join("\n"));

    return 2;
  }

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

  return withOwnProgram(() => takeAll(chosen));
}
