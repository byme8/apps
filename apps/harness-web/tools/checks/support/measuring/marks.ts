export type Marks = Window & { marks: Record<string, number>; gaps: number[]; keys: number[] };

export type Line = { what: string; limit: string; found: string; isMet: boolean | null };

export function watchOpening(): void {
  const seen = window as unknown as Marks;

  const mark = (name: string): void => {
    seen.marks[name] ??= performance.now();
  };

  seen.marks = {};

  const Plain = window.WebSocket;
  const parse = JSON.parse.bind(JSON);

  window.WebSocket = class extends Plain {
    constructor(address: string | URL) {
      super(address);
      this.addEventListener("open", () => mark("connected"));
      this.addEventListener("message", () => mark("received"));
    }
  };

  JSON.parse = (text, reviver) => {
    const value: unknown = parse(text, reviver);

    mark("parsed");

    return value;
  };

  new MutationObserver(() => {
    if (document.querySelector("[data-entry]")?.textContent) {
      mark("applied");
      requestAnimationFrame(() => setTimeout(() => mark("drawn")));
    }
  }).observe(document, { childList: true, subtree: true });
}

export function watchKeys(): void {
  const seen = window as unknown as Marks;

  seen.keys = [];

  document.addEventListener(
    "keydown",
    () => {
      const pressed = performance.now();

      requestAnimationFrame(() => {
        requestAnimationFrame(() => seen.keys.push(performance.now() - pressed));
      });
    },
    true,
  );
}

export function watchFrames(): void {
  const seen = window as unknown as Marks;
  let last = performance.now();

  seen.gaps = [];

  const look = (): void => {
    const now = performance.now();

    seen.gaps.push(now - last);
    last = now;
    requestAnimationFrame(look);
  };

  requestAnimationFrame(look);
}

export function median(values: number[]): number {
  return [...values].sort((one, other) => one - other)[Math.floor(values.length / 2)] ?? 0;
}

export function table(lines: Line[]): void {
  for (const { what, limit, found, isMet } of lines) {
    const verdict = isMet ? "met    " : "NOT MET";

    console.log(`${isMet === null ? "shown  " : verdict}  ${what} (${limit}): ${found}`);
  }
}
