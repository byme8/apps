import { type Browser, webkit } from "../../../../web/node_modules/@playwright/test";
import { fieldText, type Hidden, inHidden } from "../../support/hidden";
import { inRoom, same } from "../../support/threads";

const TYPED = "typed before it froze";
const OPEN = "[role=treeitem][aria-selected=true]";
const NOTE = "or stopped answering, so no thread is open.";
const LONGEST_MS = 40_000;

async function freezes(app: Hidden): Promise<string[]> {
  await app.type(TYPED);
  await Bun.sleep(1_000);
  await app.ask("(setTimeout(() => { for (;;); }), 1)");

  const end = Date.now() + LONGEST_MS;
  const isBack = `!!document.body && document.body.innerText.includes("${NOTE}")`;

  while ((await app.ask(isBack).catch(() => "")) !== "true") {
    if (Date.now() > end) {
      return ["the window stays frozen"];
    }
  }

  const open = await app.ask(`document.querySelectorAll('${OPEN}').length`);

  await app.ask("document.querySelector('[data-row^=\"t:\"]').click()");
  await app.untilTrue(`document.querySelector("main textarea")?.value === "${TYPED}"`);

  return [...same("open threads", open, "0"), ...same("the text", await fieldText(app), TYPED)];
}

export const engines = [webkit];

export async function check(_: Browser): Promise<string[]> {
  return process.platform === "darwin" ? inRoom((room) => inHidden(room, freezes)) : [];
}
