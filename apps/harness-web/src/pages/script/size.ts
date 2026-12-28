import { tell } from "./tell";

const root = document.documentElement;
const MOST_ECHOES = 3;
const REST_MS = 200;
let told = 0;
let echoes = 0;
let isTrial = false;
let isEcho = false;
let rest: ReturnType<typeof setTimeout> | undefined;
let width = window.innerWidth;

function height(): number {
  const body = document.body as HTMLElement | null;

  if (!body) {
    return 0;
  }

  const bottom = body.getBoundingClientRect().bottom + window.scrollY;
  const bar = window.innerHeight - root.clientHeight;

  return Math.ceil(Math.max(body.scrollHeight, bottom, root.offsetHeight) + bar);
}

function measure(): void {
  const now = height();
  const mayGrowWithItsFrame = echoes > MOST_ECHOES && now > told;

  clearTimeout(rest);

  if (mayGrowWithItsFrame) {
    rest = isEcho ? undefined : setTimeout(tryAtRest, REST_MS);
  } else if (now > 0 && now !== told) {
    told = now;
    tell({ kind: "height", height: now });
  }
}

function tryAtRest(): void {
  isTrial = true;
  told = height();
  tell({ kind: "height", height: told });
}

function resized(): void {
  const hasGrown = window.innerWidth === width && height() > told;

  echoes = hasGrown ? echoes + 1 : 0;
  isEcho = hasGrown && (isEcho || isTrial);
  isTrial = false;

  width = window.innerWidth;
}

export function followSize(): void {
  const watching = new ResizeObserver(measure);

  window.addEventListener("resize", resized);
  watching.observe(root);

  document.addEventListener("DOMContentLoaded", () => {
    watching.observe(document.body);
    measure();
  });

  window.addEventListener("load", measure);
}
