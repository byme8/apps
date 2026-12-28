import type { Browser, Locator, Page } from "../../../web/node_modules/@playwright/test";
import type { Batch, BoxAct, Change, Intent } from "../../../web/src/link/types";
import { next } from "../../../web/test/fixtures";
import { type Look, openPage } from "../app";
import { serveBatch } from "../stub";
import { pictured } from "./pictured";

type Looked<Told> = () => Told | Promise<Told>;

export type Stage = {
  page: Page;
  field: Locator;
  tell: (...changes: Change[]) => void;
  heard: () => Intent[];
  acts: () => BoxAct[];
  is: <Told>(what: string, look: Looked<Told>, wanted: Told) => Promise<void>;
  stays: <Told>(what: string, look: Looked<Told>, wanted: Told) => Promise<void>;
  button: (name: string | RegExp) => Locator;
};

export type StubCase = {
  name: string;
  batch?: Batch;
  changes?: Change[];
  look?: Look;
  play: (stage: Stage) => Promise<void>;
};

const LONGEST_MS = 4_000;
const LOOK_AGAIN_MS = 40;
const QUIET_MS = 450;
const LONGEST_FAULT = 500;
const AT_ONCE = 4;

async function lastOf<Told>(look: Looked<Told>, wanted: string): Promise<string> {
  const end = Date.now() + LONGEST_MS;
  let found = JSON.stringify(await look());

  while (found !== wanted && Date.now() < end) {
    await Bun.sleep(LOOK_AGAIN_MS);
    found = JSON.stringify(await look());
  }

  return found;
}

type Stub = Awaited<ReturnType<typeof serveBatch>>;

function stageOf(page: Page, stub: Stub, faults: string[]): Stage {
  let number = 1;
  const heard = (): Intent[] => stub.heard as Intent[];

  const is: Stage["is"] = async (what, look, wanted) => {
    const text = JSON.stringify(wanted);
    const found = await lastOf(look, text);

    if (found !== text) {
      faults.push(`${what}: ${found} instead of ${text}`);
    }
  };

  return {
    page,
    field: page.getByRole("textbox", { name: "Message", exact: true }),
    heard,
    acts: () => heard().flatMap((intent) => (intent.kind === "compose" ? [intent.act] : [])),
    button: (name) => page.getByRole("button", { name, exact: typeof name === "string" }),
    is,
    stays: async (what, look, wanted) => {
      await page.waitForTimeout(QUIET_MS);
      await is(what, look, wanted);
    },
    tell: (...changes) => {
      number += 1;
      stub.send(next(number, ...changes));
    },
  };
}

async function played(browser: Browser, one: StubCase): Promise<string[]> {
  const stub = await serveBatch(one.batch ?? pictured(...(one.changes ?? [])));
  const found: string[] = [];

  try {
    const { page, faults, close } = await openPage(browser, stub, one.look);

    try {
      await one.play(stageOf(page, stub, found));
    } catch (error) {
      found.push(
        Bun.stripANSI(String(error))
          .replaceAll(/\s*\n\s*/g, " | ")
          .slice(0, LONGEST_FAULT),
      );
    } finally {
      found.push(...faults);
      await close();
    }
  } finally {
    await stub.stop();
  }

  return found.map((fault) => `${one.name}: ${fault}`);
}

export async function playStubs(browser: Browser, cases: StubCase[]): Promise<string[]> {
  const found: string[] = [];

  for (let at = 0; at < cases.length; at += AT_ONCE) {
    const some = cases.slice(at, at + AT_ONCE);
    const faults = await Promise.all(some.map((one) => played(browser, one)));

    found.push(...faults.flat());
  }

  return found;
}

export function valueOf(field: Locator): () => Promise<string> {
  return () => field.inputValue();
}

export function hasFocus(field: Locator): () => Promise<boolean> {
  return () => field.evaluate((element) => element === document.activeElement);
}

export async function caretOf(field: Locator): Promise<number[]> {
  return field.evaluate((element) => {
    const { selectionStart, selectionEnd } = element as HTMLTextAreaElement;

    return [selectionStart, selectionEnd];
  });
}
