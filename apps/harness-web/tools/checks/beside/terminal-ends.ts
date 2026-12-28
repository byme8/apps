import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import { type App, openPage, startApp } from "../app";
import { type Case, playAll, shortened } from "../support/cases";
import { untilGone } from "../support/processes";
import {
  enter,
  KEY,
  openShell,
  runningOf,
  screenOf,
  untilClosed,
  untilRunning,
} from "../support/terminal/shell";
import { answeredThreads, listOf, openThread, same, threadRow } from "../support/threads";

const DEAF = `trap "" HUP TERM`;
const JOBS = 6;
const AFTER_EXIT_MS = 1_500;

function jobsOf(tag: string): string {
  return [
    `sleep ${tag}1 &`,
    `sleep ${tag}2 & disown;`,
    `nohup sleep ${tag}3 >/dev/null 2>&1 &`,
    `(sleep ${tag}4 &);`,
    `perl -e 'use POSIX; if (fork == 0) { setsid; exec "sleep", "${tag}5" }';`,
    `sh -c '${DEAF}; sleep ${tag}6'`,
  ].join(" ");
}

async function startsJobs(page: Page, tag: string): Promise<number[]> {
  await openShell(page);
  await enter(page, jobsOf(tag));
  await untilRunning(tag, JOBS);

  return runningOf(tag);
}

async function atQuit(page: Page, app: App): Promise<string[]> {
  const pids = await startsJobs(page, "9811");

  await page.keyboard.press("ControlOrMeta+q");

  return [...same("the end", await app.ended, 0), ...(await untilGone(pids))];
}

async function atRemoval(page: Page): Promise<string[]> {
  await answeredThreads(page, ["Stays", "Goes"]);
  await openThread(page, "Stays");

  const kept = await staysOne(page);

  await openThread(page, "Goes");

  const pids = await startsJobs(page, "9813");

  await page.keyboard.press(KEY);
  await threadRow(page, "Goes").click({ button: "right" });
  await page.getByRole("menuitem", { name: /^Remove/ }).click();
  await threadRow(page, "Goes").waitFor({ state: "detached" });

  const questions = await page.getByRole("alertdialog").count();

  return [
    ...(await untilGone(pids)),
    ...same("questions about the shell", questions, 0),
    ...same("jobs of the other thread", runningOf("9815").length, kept),
    ...same("threads left", await listOf(page).locator('[data-row^="t:"]').count(), 1),
  ];
}

async function staysOne(page: Page): Promise<number> {
  await openShell(page);
  await enter(page, "sleep 98151 &");
  await untilRunning("9815", 1);

  return 1;
}

async function atDiscard(page: Page): Promise<string[]> {
  const pids = await startsJobs(page, "9816");

  await threadRow(page, "New thread").click({ button: "right" });
  await page.getByRole("menuitem", { name: "Discard draft" }).click();

  return untilGone(pids);
}

async function atExit(page: Page, app: App): Promise<string[]> {
  await openShell(page);
  await enter(page, "sleep 98141 & disown; exit");
  await untilClosed(page);
  await page.waitForTimeout(AFTER_EXIT_MS);

  const pids = runningOf("9814");

  await openShell(page);

  const shown = await screenOf(page);

  await page.keyboard.press("ControlOrMeta+q");

  return [
    ...same("jobs put away that outlive the shell", pids.length, 1),
    ...same("the new shell", shown.includes("98141"), false),
    ...same("the end", await app.ended, 0),
    ...(await untilGone(pids)),
  ];
}

async function atKill(browser: Browser): Promise<string[]> {
  const app = await startApp();
  const { page, close } = await openPage(browser, app);

  try {
    const pids = await startsJobs(page, "9812");

    await app.kill();

    return await untilGone(pids);
  } catch (error) {
    await app.stop().catch(() => {});

    return [shortened(error)];
  } finally {
    await close();
  }
}

export async function check(browser: Browser): Promise<string[]> {
  if (process.platform !== "darwin") {
    return [];
  }

  const cases: Case[] = [
    { name: "quit", play: atQuit },
    { name: "a removed thread", play: atRemoval },
    { name: "a discarded draft", play: atDiscard },
    { name: "a shell that ends itself", play: atExit },
  ];

  const killed = await atKill(browser);

  return [...(await playAll(browser, cases)), ...killed.map((fault) => `kill -9: ${fault}`)];
}
