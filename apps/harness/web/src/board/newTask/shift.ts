import { isOfInputMethod } from "@nobs/ui-kit-web/input-method";

export const TAP_MS = 400;

export type Taps = { pressed: number | null; released: number | null };

export const NO_TAPS: Taps = { pressed: null, released: null };

type Heard = { taps: Taps; isTwice: boolean };

export function pressedShift({ pressed, released }: Taps, at: number): Taps {
  return pressed === null ? { pressed: at, released } : NO_TAPS;
}

export function releasedShift({ pressed, released }: Taps, at: number): Heard {
  if (pressed === null || at - pressed >= TAP_MS) {
    return { taps: NO_TAPS, isTwice: false };
  }

  const isTwice = released !== null && at - released < TAP_MS;

  return { taps: isTwice ? NO_TAPS : { pressed: null, released: at }, isTwice };
}

function isAlone(event: KeyboardEvent): boolean {
  const { key, repeat, altKey, ctrlKey, metaKey } = event;

  return key === "Shift" && !(repeat || altKey || ctrlKey || metaKey || isOfInputMethod(event));
}

export function followShift(run: () => void): void {
  let taps = NO_TAPS;

  const forget = (): void => {
    taps = NO_TAPS;
  };

  const press = (event: KeyboardEvent): void => {
    taps = isAlone(event) ? pressedShift(taps, event.timeStamp) : NO_TAPS;
  };

  const release = (event: KeyboardEvent): void => {
    const heard = releasedShift(isAlone(event) ? taps : NO_TAPS, event.timeStamp);

    ({ taps } = heard);

    if (heard.isTwice) {
      run();
    }
  };

  window.addEventListener("keydown", press, true);
  window.addEventListener("keyup", release, true);
  window.addEventListener("pointerdown", forget, true);
  window.addEventListener("blur", forget);
}
