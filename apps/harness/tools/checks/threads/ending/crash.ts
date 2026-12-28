import { type Browser, webkit } from "../../../../web/node_modules/@playwright/test";
import { fieldText, type Hidden, inHidden } from "../../support/hidden";
import { inRoom, same } from "../../support/threads";

const TYPED = "typed a second ago";
const OPEN = "[role=treeitem][aria-selected=true]";
const UNSEEN = "visible=false active=false";
const NOTE = "The window failed three times or stopped answering, so no thread is open.";

async function killPage(app: Hidden): Promise<void> {
  await app.ask("(window.isOld = true)");
  app.order("pid");

  const pid = Number(await app.hear("pid"));

  if (pid <= 1) {
    throw new Error("the page has no process");
  }

  process.kill(pid, "SIGKILL");
  await Bun.sleep(300);
  await app.untilTrue("!window.isOld && !!document.querySelector('main')");
}

async function comesBack(app: Hidden): Promise<string[]> {
  await app.type(TYPED);
  await Bun.sleep(1_000);
  await killPage(app);
  await app.untilTrue(`document.querySelector("main textarea")?.value === "${TYPED}"`);
  app.order("state");

  return same("the window", (await app.hear("state")).startsWith(UNSEEN), true);
}

async function thirdTime(app: Hidden): Promise<string[]> {
  await app.type(TYPED);
  await Bun.sleep(1_000);

  for (let time = 0; time < 3; time += 1) {
    await killPage(app);
  }

  await app.untilTrue(`document.body.innerText.includes("${NOTE}")`);

  const open = await app.ask(`document.querySelectorAll('${OPEN}').length`);

  await app.ask("document.querySelector('[data-row^=\"t:\"]').click()");
  await app.untilTrue(`document.querySelectorAll('${OPEN}').length === 1`);
  await app.untilTrue(`document.querySelector("main textarea").value === "${TYPED}"`);

  const isStill = await app.ask(`document.body.innerText.includes("${NOTE}")`);

  return [
    ...same("open threads after the third", open, "0"),
    ...same("the note with a thread open", isStill, "false"),
    ...same("the text", await fieldText(app), TYPED),
  ];
}

export const engines = [webkit];

export async function check(_: Browser): Promise<string[]> {
  if (process.platform !== "darwin") {
    return [];
  }

  const once = await inRoom((room) => inHidden(room, comesBack));
  const thrice = await inRoom((room) => inHidden(room, thirdTime));

  return [
    ...once.map((fault) => `one second after typing: ${fault}`),
    ...thrice.map((fault) => `the third time: ${fault}`),
  ];
}
