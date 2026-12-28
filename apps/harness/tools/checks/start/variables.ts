import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { config } from "../../cargo-args";
import type { App, Room } from "../app";
import { type Bare, binOf, inBare, OWN, putBun, putStub } from "../support/start/bare";
import { helpersOf } from "../support/processes";
import { same, until } from "../support/threads";
import { pageOf } from "../support/windows";

const FIRST_MESSAGE = "mine";
const SAID = "This scenario was saved by hand.";
const CLAUDE = "2.1.999";
const LONGEST_MS = 20_000;
const TOKEN = /[0-9a-f]{64}/;

type Told = { args: string; isBundle: boolean };

function saved({ root }: Room): string {
  return join(root, "saved");
}

function shared({ home }: Room): string {
  return join(home, ".apps", "appearance.txt");
}

async function serverArgs({ pid }: App, data: string): Promise<Told> {
  const helpers = (await helpersOf(pid)).join(",");
  const told = Bun.spawnSync(["ps", "-ww", "-o", "args=", "-p", helpers]).stdout.toString();
  const line = told.split("\n").find((one) => one.includes(".mjs")) ?? "";
  const [before = "", args = ""] = line.split(".mjs");
  const folder = join(data, "server");

  return { args: args.trim(), isBundle: before.includes(` ${folder}/`) && !TOKEN.test(line) };
}

function isServer({ args, isBundle }: Told, wanted: string) {
  return [
    ...same("the bundle in its data folder, without the token", isBundle, true),
    ...same("the arguments of the server", args, wanted),
  ];
}

async function hasData(folder: string): Promise<void> {
  await until(() => existsSync(join(folder, "harness.db")), `${folder} holds the data`);
}

function bareFake(room: Room): Bare {
  putBun(room);

  return {};
}

async function plain(_: Page, app: App): Promise<string[]> {
  const own = join(app.room.home, OWN, "fake");
  const inTree = join(config.root, "server", "scenarios");

  await hasData(own);

  const wanted = `--fake --scenarios ${inTree} --sessions ${join(own, "sessions")} --console`;

  return isServer(await serverArgs(app, own), wanted);
}

function steered(room: Room): Bare {
  putBun(room);
  mkdirSync(saved(room));
  mkdirSync(join(room.home, ".apps"));
  writeFileSync(shared(room), "light");

  const mine = { about: "Says a sentence", acts: [{ do: "say", text: SAID }] };

  writeFileSync(join(saved(room), `${FIRST_MESSAGE}.json`), JSON.stringify(mine));

  return {
    args: ["--fake", "--no-console"],
    env: {
      HARNESS_DATA_DIR: room.data,
      HARNESS_SCENARIOS: saved(room),
      HARNESS_DEV_PROMPT: FIRST_MESSAGE,
      HARNESS_FAKE_SPEED: "fast",
      A_APPEARANCE: "dark",
    },
  };
}

async function asSteered(page: Page, app: App): Promise<string[]> {
  const { room } = app;

  const reply = page.locator('[data-entry][data-kind="text"]').getByText(SAID);

  await reply.waitFor({ timeout: LONGEST_MS });

  await page.locator("html.dark").waitFor({ state: "attached" });
  await hasData(room.data);

  const messages = page.locator("[data-entry]").getByText(FIRST_MESSAGE, { exact: true });
  const sent = await messages.count();

  await page.reload();
  await reply.waitFor();

  const wanted = `--fake --scenarios ${saved(room)} --sessions ${join(room.data, "sessions")}`;

  return [
    ...isServer(await serverArgs(app, room.data), wanted),
    ...same("the first message", sent, 1),
    ...same("the first message after a reload", await messages.count(), 1),
    ...same("the shared file", readFileSync(shared(room), "utf8"), "light"),
    ...same("a folder in the home", existsSync(join(room.home, OWN)), false),
  ];
}

function fromFinder(room: Room): Bare {
  putBun(room);
  putStub(room, "claude", `console.log("${CLAUDE} (Claude Code)");`);

  const path = `${binOf(room)}:/usr/bin:/bin`;

  writeFileSync(join(room.home, ".zprofile"), `export PATH=${JSON.stringify(path)}\n`);

  return { args: [], env: { PATH: "/usr/bin:/bin", SHELL: "/bin/zsh" } };
}

async function finds(page: Page, app: App): Promise<string[]> {
  await page.getByRole("button", { name: "Settings", exact: true }).first().click();

  const browser = page.context().browser();

  if (!browser) {
    return ["no browser"];
  }

  const settings = await pageOf(browser, app, "settings");
  const main = settings.page.locator("main");

  for (const words of [CLAUDE, join(binOf(app.room), "claude"), join(binOf(app.room), "bun")]) {
    await main.getByText(words).first().waitFor();
  }

  const own = join(app.room.home, OWN);

  await hasData(own);
  await settings.close();

  return [...settings.faults, ...isServer(await serverArgs(app, own), "")];
}

export async function check(browser: Browser): Promise<string[]> {
  const found = await inBare(browser, bareFake, plain);
  const set = await inBare(browser, steered, asSteered);
  const opened = await inBare(browser, fromFinder, finds);

  return [
    ...found.map((fault) => `without variables: ${fault}`),
    ...set.map((fault) => `with variables: ${fault}`),
    ...opened.map((fault) => `as from Finder: ${fault}`),
  ];
}
