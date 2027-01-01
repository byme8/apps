import type { Locator, Page } from "../../../../web/node_modules/@playwright/test";

export type Shown = { rows: string; below: string; patches: string; keys: string[] };

type State = {
  isExpanded: string | null;
  isChecked: string | null;
  isDisabled: boolean;
  isInRow: boolean;
  isLeftOut: boolean;
  field: { text: string; hint: string } | null;
};

type Reading = Window & { textOf: (root: Node, isWanted: (at: Element) => boolean) => string };

const CONTROLS = ["button", "textarea", "input", "[role]"].join(", ");
const ROLES = ["button", "textbox", "radio", "checkbox", "combobox", "switch"];
const NAMED = /^- '?(\w+)(?: ("(?:[^"\\]|\\.)*"))?/;

const STATES = [
  "[+-]\\d+",
  "Needs permission|Needs an answer|Failed|Declined|Rejected|Withdrawn|Cancelled|Not finished",
  "done|running",
].join("|");

const AFTER_TITLE = new RegExp(`(?:[,\\s]+(?:${STATES}))+$`, "i");

function installReading(): void {
  const isShown = (at: Element): boolean => {
    const isDrawn = at.checkVisibility({ visibilityProperty: true, opacityProperty: true });

    return (
      isDrawn && parseFloat(getComputedStyle(at).fontSize) > 1 && !at.closest(".sr-only, textarea")
    );
  };

  (window as unknown as Reading).textOf = (root, isWanted) => {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const words: string[] = [];

    while (walker.nextNode()) {
      const at = walker.currentNode.parentElement;

      if (at && !at.closest("kbd, style, script, time") && isShown(at) && isWanted(at)) {
        words.push(walker.currentNode.nodeValue ?? "");
      }
    }

    return words.join(" ");
  };
}

function lookAround(): Shown {
  const { textOf } = window as unknown as Reading;
  const main = document.querySelector("main") ?? document.body;
  const conversation = document.querySelector('[data-testid="conversation"]') ?? document.body;
  const { DOCUMENT_POSITION_FOLLOWING: after } = Node;

  const entries = [...conversation.querySelectorAll("[data-entry]")]
    .filter((entry) => !entry.parentElement?.closest("[data-entry]"))
    .map((entry) => ({ entry, top: entry.getBoundingClientRect().top }))
    .sort((one, other) => one.top - other.top);

  const isBelow = (at: Element): boolean => {
    const isBeside = conversation.contains(at) || at.closest("aside") !== null;

    return !isBeside && (conversation.compareDocumentPosition(at) & after) !== 0;
  };

  const roots = [...main.querySelectorAll("*")].flatMap(({ shadowRoot }) => shadowRoot ?? []);
  const keys = [...main.querySelectorAll("kbd")].filter((key) => key.checkVisibility());

  return {
    rows: entries.map(({ entry }) => textOf(entry, () => true)).join(" "),
    below: textOf(main, isBelow),
    patches: roots.map((root) => textOf(root, () => true)).join("\n"),
    keys: keys.map(({ textContent }) => textContent),
  };
}

export async function shownIn(page: Page): Promise<Shown> {
  await page.evaluate(installReading);

  return page.evaluate(lookAround);
}

function stateOf(element: Element): State {
  const conversation = document.querySelector('[data-testid="conversation"]');
  const { DOCUMENT_POSITION_FOLLOWING: after } = Node;
  const isField = element instanceof HTMLTextAreaElement || element instanceof HTMLInputElement;
  const isBefore = !((conversation?.compareDocumentPosition(element) ?? after) & after);
  const isNative = element instanceof HTMLInputElement && element.type === "checkbox";

  return {
    isExpanded: element.getAttribute("aria-expanded"),
    isChecked: element.getAttribute("aria-checked") ?? (isNative ? String(element.checked) : null),
    isDisabled: element.matches(':disabled, [aria-disabled="true"]'),
    isInRow: element.closest("[data-entry]") !== null,
    isLeftOut:
      element.getRootNode() !== document ||
      isBefore ||
      element.closest("aside") !== null ||
      (element.closest(".markdown") !== null && !element.matches("button")),
    field: isField ? { text: element.value, hint: element.placeholder } : null,
  };
}

function lineOf(role: string, name: string, state: State): string {
  const { isExpanded, isChecked, isDisabled, isInRow, field } = state;
  const isRow = isInRow && isExpanded !== null;
  const shown = isRow ? name.replaceAll("\u2212", "-").replace(AFTER_TITLE, "") : name;
  const words = [isRow ? "row" : role, JSON.stringify(shown)];

  if (field && role === "textbox") {
    words.push(`(${field.hint})`, "=", JSON.stringify(field.text));
  }

  if (isExpanded !== null) {
    words.push(isExpanded === "true" ? "open" : "closed");
  }

  if (isChecked !== null) {
    words.push(isChecked === "true" ? "on" : "off");
  }

  return [...words, ...(isDisabled ? ["disabled"] : [])].join(" ");
}

export async function namesOf(control: Locator): Promise<{ role: string; name: string }> {
  const [first = ""] = (await control.ariaSnapshot()).split("\n");
  const [, role = "", quoted = '""'] = NAMED.exec(first.replaceAll("''", "'")) ?? [];

  return { role, name: JSON.parse(quoted) as string };
}

export async function controlsIn(page: Page): Promise<string[]> {
  const found = page.locator("main").locator(CONTROLS);
  const lines: string[] = [];

  for (const control of await found.all()) {
    const { role, name } = await namesOf(control);

    if (ROLES.includes(role)) {
      const state = await control.evaluate(stateOf);

      if (!state.isLeftOut) {
        lines.push(lineOf(role, name, state));
      }
    }
  }

  return lines;
}
