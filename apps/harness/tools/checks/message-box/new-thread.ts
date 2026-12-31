import type { Browser } from "../../../web/node_modules/@playwright/test";
import type { Change, Folder, Head, Intent } from "../../../web/src/link/types";
import { PLACED, whole } from "../../../web/test/fixtures";
import { box } from "../../../web/test/fixtures/message-box";
import { focusedIn, settle } from "../support/acting";
import { hasFocus, playStubs, type Stage, type StubCase, valueOf } from "../support/stubbed";

const READY = box({ canSend: true });

const HEAD: Head = {
  thread: 1,
  title: "New thread",
  folder: "site",
  path: "/work/site",
  isDraft: true,
  hasSession: false,
  asksBeforeRemoval: false,
  unknownAgent: null,
  placed: PLACED,
  place: null,
};

function folders(names: string[], chosen: string[] = []): Change {
  const all = names.map((name): Folder => {
    return {
      path: `/work/${name}`,
      name,
      isChosen: chosen.includes(name),
      isRemovable: true,
      symbolsFrom: null,
    };
  });

  return { kind: "folders", folders: all };
}

function draft(head: Head | null, ...more: Change[]) {
  const base = whole(1, {}, []);
  const list: Change = { kind: "list", isListed: true, items: [] };

  return {
    ...base,
    changes: [...base.changes, list, { kind: "head", head }, READY, ...more] as Change[],
  };
}

function begun({ heard }: Stage): () => Intent[] {
  return () => heard().filter(({ kind }) => kind === "new" || kind === "addFolder");
}

async function atOnce(stage: Stage): Promise<void> {
  const { button, tell, is } = stage;

  await button("New thread").click();
  await is("with one folder", begun(stage), [{ kind: "new", folder: "/work/site" }]);
  tell(folders(["site", "nobs"], ["nobs"]));
  await settle(stage.page);
  await button("New thread").click();

  await is("with one in the filter", () => begun(stage)().at(-1), {
    kind: "new",
    folder: "/work/nobs",
  });
}

async function none(stage: Stage): Promise<void> {
  await stage.button("New thread").click();
  await stage.is("with no folder", begun(stage), [{ kind: "addFolder" }]);
}

async function asks(stage: Stage): Promise<void> {
  const { page, button, field, is } = stage;
  const list = page.getByRole("dialog", { name: "New thread" });
  const names = (): Promise<string[]> => list.getByRole("option").allInnerTexts();

  await field.click();
  await button("New thread").click();
  await is("the folders", names, ["site", "nobs", "tools", "Add folder…"]);
  await is("the focus", () => focusedIn(page), "New thread in…");
  await page.keyboard.press("Escape");
  await is("closed", () => list.count(), 0);
  await is("the focus after it", hasFocus(field), true);
  await is("nothing began", begun(stage), []);
  await button("New thread").click();
  await is("the focus again", () => focusedIn(page), "New thread in…");
  await page.keyboard.type("oo");
  await is("filtered", names, ["tools"]);
  await page.keyboard.press("Enter");
  await is("began", begun(stage), [{ kind: "new", folder: "/work/tools" }]);
  await button("New thread").click();
  await list.getByRole("option", { name: "Add folder…" }).click();
  await is("added", () => begun(stage)().at(-1), { kind: "addFolder" });
}

async function moved(stage: Stage): Promise<void> {
  const { page, button, field, acts, tell, is } = stage;
  const items = page.getByRole("option");
  const title = page.getByRole("heading", { name: /What should we build in/ });

  await field.click();
  await page.keyboard.type("Build it");
  await button("Folder: site").click();
  await is("the focus", () => focusedIn(page), "Search folders");
  await items.filter({ hasText: "nobs" }).click();
  await is("told", acts, [{ kind: "moveDraft", folder: "/work/nobs" }]);
  await is("the focus after it", hasFocus(field), true);
  tell({ kind: "head", head: { ...HEAD, folder: "nobs", path: "/work/nobs" } });

  await is(
    "the headline",
    async () => (await title.innerText()).replaceAll(/\s+/g, " "),
    "What should we build in nobs ?",
  );

  await is("the text", valueOf(field), "Build it");
  await button("Folder: nobs").click();

  await is(
    "the current one",
    () => page.getByRole("option", { selected: true }).innerText(),
    "nobs",
  );

  await items.filter({ hasText: "Add folder…" }).click();
  await is("told", () => acts().at(-1), { kind: "moveDraft", folder: null });
  await button("Folder: nobs").click();
  await page.keyboard.press("Enter");
  await is("the same folder tells nothing", async () => (await settle(page), acts().length), 2);
  tell({ kind: "head", head: { ...HEAD, isDraft: false } });
  await is("no headline for a thread", () => title.count(), 0);
}

async function byKey(stage: Stage): Promise<void> {
  await stage.field.click();
  await stage.page.keyboard.press("ControlOrMeta+n");
  await stage.is("began", begun(stage), [{ kind: "new", folder: null }]);
}

const THREE = folders(["nobs", "site", "tools"]);

const CASES: StubCase[] = [
  { name: "one", batch: draft(null, folders(["site"])), play: atOnce },
  { name: "none", batch: draft(null, folders([])), play: none },
  { name: "several", batch: draft(HEAD, THREE), play: asks },
  { name: "headline", batch: draft(HEAD, THREE), play: moved },
  { name: "key", batch: draft(HEAD, THREE), play: byKey },
];

export function check(browser: Browser): Promise<string[]> {
  return playStubs(browser, CASES);
}
