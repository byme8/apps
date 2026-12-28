import { type Place, tell } from "./tell";

const HELD_MS = 1_000;
const BY_THE_USER = ["wheel", "pointerdown", "keydown", "touchmove"];

let wanted: Place | undefined;
let isWaiting = false;
let holding: ReturnType<typeof setTimeout> | undefined;

function say(): void {
  tell({ kind: "scrolled", x: window.scrollX, y: window.scrollY });
}

function scrolled(): void {
  if (isWaiting || wanted) {
    return;
  }

  isWaiting = true;

  requestAnimationFrame(() => {
    isWaiting = false;

    if (!wanted) {
      say();
    }
  });
}

function goThere(): void {
  if (wanted) {
    window.scrollTo({ left: wanted.x, top: wanted.y, behavior: "instant" });
  }
}

function letGo(): void {
  if (wanted) {
    clearTimeout(holding);
    wanted = undefined;
    say();
  }
}

export function goTo(place: Place): void {
  clearTimeout(holding);
  wanted = place;
  goThere();
  holding = setTimeout(letGo, HELD_MS);
  tell({ kind: "placed" });
}

export function followPlace(): void {
  const growing = new ResizeObserver(goThere);

  window.addEventListener("scroll", scrolled, { passive: true });
  growing.observe(document.documentElement);
  document.addEventListener("DOMContentLoaded", () => growing.observe(document.body));

  for (const event of BY_THE_USER) {
    window.addEventListener(event, letGo, { capture: true, passive: true });
  }
}
