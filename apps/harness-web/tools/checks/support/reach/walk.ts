import type { Locator, Page } from "../../../../web/node_modules/@playwright/test";
import { namesOf } from "../words/reading";

export type Walked = { reached: string[]; faults: string[] };

type Visit = (focused: Locator, name: string) => Promise<string[]>;
type Walking = { spared?: RegExp[]; visit?: Visit };

type Found = { isReached: boolean; isInSet: boolean };
type Asked = [mark: string, sets: string, leftOut: string];

const MOST_TABS = 120;
const FADE_MS = 180;
const TIPS_GONE_MS = 500;
const AGAIN = 3;
const SHOWN = 90;
const MARK = "data-was-reached";

const CONTROLS = [
  "button",
  "a[href]",
  "input",
  "textarea",
  "select",
  "[tabindex]",
  "[role='button']",
  "[role='treeitem']",
  "[role='option']",
  "[role='menuitem']",
  "[role='radio']",
  "[role='checkbox']",
  "[role='switch']",
  "[role='separator'][aria-valuenow]",
].join(", ");

const SETS = [
  "[role='tree']",
  "[role='listbox']",
  "[role='menu']",
  "[role='radiogroup']",
  "[role='toolbar']",
  "[role='group'][data-orientation]",
].join(", ");

const LEFT_OUT = [
  ":disabled",
  "[aria-disabled='true']",
  "[role$='dialog']",
  "[role='region']",
  "section",
  "aside",
  "input[type='hidden']",
  "input[type='file']",
].join(", ");

function lookOf(focused: Element): string {
  const looks: string[] = [];

  for (let at: Element | null = focused; at && looks.length < 4; at = at.parentElement) {
    const { outlineStyle, outlineColor, outlineWidth, boxShadow, borderColor } =
      getComputedStyle(at);

    const outline = outlineStyle === "none" ? "" : `${outlineColor} ${outlineWidth}`;
    const before = getComputedStyle(at, "::before").boxShadow;

    looks.push([outline, boxShadow, borderColor, before].join(" "));
  }

  return looks.join(" / ");
}

async function hasRing(page: Page): Promise<boolean> {
  const focused = await page.locator("*:focus").last().elementHandle();

  if (!focused) {
    return false;
  }

  await page.waitForTimeout(FADE_MS);

  const withFocus = await focused.evaluate(lookOf);

  await focused.evaluate((element) => (element as HTMLElement).blur());
  await page.waitForTimeout(FADE_MS);

  const without = await focused.evaluate(lookOf);

  await focused.evaluate((element) => {
    (element as HTMLElement).focus({ preventScroll: true, focusVisible: true } as FocusOptions);
  });

  return withFocus !== without;
}

function mark(focused: Element, name: string): { isAgain: boolean; isField: boolean } {
  const isAgain = focused.hasAttribute(name);

  focused.setAttribute(name, "");

  return { isAgain, isField: focused.matches("input, textarea, iframe, .xterm *") };
}

function look(control: Element, [name, sets, leftOut]: Asked): Found | null {
  const isShown = control.checkVisibility({ visibilityProperty: true, opacityProperty: false });
  const isHeard = !control.closest("[inert], [aria-hidden='true'], [data-base-ui-inert]");
  const isPart = (control.parentElement?.closest("button, [role='option']") ?? null) !== null;
  const { width, height } = control.getBoundingClientRect();
  const isOff = control.matches(leftOut);

  if (!isShown || !isHeard || isPart || isOff || width < 2 || height < 2) {
    return null;
  }

  const set = control.closest(sets);
  const isSetReached = !!set?.matches(`[${name}]`) || !!set?.querySelector(`[${name}]`);

  return { isReached: control.hasAttribute(name), isInSet: set !== control && isSetReached };
}

async function faultOf(control: Locator, found: Found, spared: RegExp[]): Promise<string[]> {
  const { role, name } = await namesOf(control);
  const markup = (await control.evaluate(({ outerHTML }) => outerHTML)).slice(0, SHOWN);
  const isSpared = spared.some((one) => one.test(name));
  const isMissed = !found.isReached && !found.isInSet && !isSpared;

  return [
    ...(name === "" && role !== "" ? [`a ${role} has no name: ${markup}`] : []),
    ...(isMissed ? [`Tab does not reach ${role} "${name || markup}"`] : []),
  ];
}

async function missed(page: Page, spared: RegExp[]): Promise<string[]> {
  const faults: string[] = [];

  await page.waitForTimeout(TIPS_GONE_MS);

  for (const control of await page.locator(CONTROLS).all()) {
    const found = await control.evaluate(look, [MARK, SETS, LEFT_OUT] as Asked);

    faults.push(...(found ? await faultOf(control, found, spared) : []));
  }

  return faults;
}

async function forget(page: Page): Promise<void> {
  await page.evaluate((name) => {
    document.querySelectorAll(`[${name}]`).forEach((element) => element.removeAttribute(name));
  }, MARK);
}

export async function walk(page: Page, { spared = [], visit }: Walking = {}): Promise<Walked> {
  const reached: string[] = [];
  const faults: string[] = [];
  let again = 0;

  await forget(page);

  for (let pressed = 0; pressed < MOST_TABS && again < AGAIN; pressed += 1) {
    await page.keyboard.press("Tab");

    const focused = page.locator("*:focus").last();

    if ((await page.locator("*:focus").count()) === 0) {
      continue;
    }

    const { isAgain, isField } = await focused.evaluate(mark, MARK);

    again = isAgain ? again + 1 : 0;

    if (!isAgain) {
      const { role, name } = await namesOf(focused);
      const isRinged = isField || spared.some((one) => one.test(name)) || (await hasRing(page));

      reached.push(name);
      faults.push(...(name === "" ? [`a ${role} without a name takes the focus`] : []));
      faults.push(...(isRinged ? [] : [`"${name}" shows no ring`]));
      faults.push(...((await visit?.(focused, name)) ?? []));
    }
  }

  return { reached, faults: [...faults, ...(await missed(page, spared))] };
}
