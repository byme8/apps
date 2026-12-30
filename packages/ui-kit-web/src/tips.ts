import { hasPopup, isInPopup } from "./place";

export type Tip = { over: HTMLElement; text: string };
type Show = (tip: Tip | null) => void;

const REST_MS = 500;
const SOON_MS = 300;

function tipAt(target: EventTarget | null): HTMLElement | null {
  return target instanceof Element ? target.closest<HTMLElement>("[data-tip]") : null;
}

function tipping(show: Show) {
  let over: HTMLElement | null = null;
  let waiting: ReturnType<typeof setTimeout> | undefined;
  let isShown = false;
  let hiddenAt = -SOON_MS;

  const hide = (): void => {
    clearTimeout(waiting);

    if (isShown) {
      isShown = false;
      hiddenAt = performance.now();
      show(null);
    }
  };

  const appear = (): void => {
    const text = over?.dataset.tip;

    if (over?.isConnected && text && (!hasPopup() || isInPopup(over))) {
      isShown = true;
      show({ over, text });
    }
  };

  const point = ({ target }: Event): void => {
    const now = tipAt(target);

    if (now !== over) {
      hide();
      over = now;
      waiting = setTimeout(appear, performance.now() - hiddenAt < SOON_MS ? 0 : REST_MS);
    }
  };

  return { hide, point };
}

export function followTips(show: Show): () => void {
  const ended = new AbortController();
  const { signal } = ended;
  const { hide, point } = tipping(show);

  document.addEventListener("pointerover", point, { signal });
  document.documentElement.addEventListener("pointerleave", point, { signal });

  for (const event of ["pointerdown", "scroll", "wheel"]) {
    document.addEventListener(event, hide, { capture: true, passive: true, signal });
  }

  window.addEventListener("keydown", hide, { capture: true, passive: true, signal });

  return () => {
    hide();
    ended.abort();
  };
}
