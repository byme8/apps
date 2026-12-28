type Unfolded = { at: number; before: number; until: number };

const BUTTON = "[data-expand-button]";
const WORDS = "[data-unmodified-lines]";
const REDRAWN_MS = 1_000;

const unfolded = new WeakMap<HTMLElement, Unfolded>();

function goOn({ parentElement: lines }: HTMLElement, next: HTMLElement | undefined): void {
  if (next) {
    next.focus();
  } else if (lines) {
    lines.tabIndex = -1;
    lines.focus({ preventScroll: true });
  }
}

function isLost(diff: HTMLElement): boolean {
  const { activeElement } = document;

  return [document.body, diff, diff.parentElement].includes(activeElement as HTMLElement | null);
}

export function reachUnfolding(diff: HTMLElement): void {
  const all = diff.shadowRoot?.querySelectorAll<HTMLElement>(BUTTON) ?? [];
  const buttons = [...all].filter((button) => button.checkVisibility());
  const last = unfolded.get(diff);

  for (const [at, button] of buttons.entries()) {
    button.tabIndex = 0;
    button.ariaLabel = button.parentElement?.querySelector(WORDS)?.textContent ?? "";

    button.onkeydown = (event) => {
      if (event.key === "Enter" || event.key === " ") {
        const until = performance.now() + REDRAWN_MS;

        event.preventDefault();
        unfolded.set(diff, { at, before: buttons.length, until });
        button.click();
      }
    };
  }

  if (last && last.before !== buttons.length && performance.now() < last.until && isLost(diff)) {
    goOn(diff, buttons[last.at]);
  }
}
