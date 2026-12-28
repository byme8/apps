const OVERLAYS = "[data-base-ui-portal], [data-base-ui-focus-guard]";

const POPUPS = [
  '[data-slot="menu-popup"]',
  '[data-slot="combobox-popup"]',
  '[data-slot="popover-popup"]',
  '[data-slot="picture-popup"]',
].join(", ");

export function isInPopup(element: Element): boolean {
  return element.closest(POPUPS) !== null;
}

const PASSING = "[data-passing]";

let last: HTMLElement | null = null;
let isByKey = false;

export function hasPopup(): boolean {
  return document.querySelector(POPUPS) !== null;
}

export function isMenuKey({ key, shiftKey }: Pick<KeyboardEvent, "key" | "shiftKey">): boolean {
  return key === "ContextMenu" || (key === "F10" && shiftKey);
}

export function focusOn(place: HTMLElement | null | undefined): boolean {
  place?.focus({ preventScroll: true, focusVisible: isByKey });

  return place !== null && place !== undefined && document.activeElement === place;
}

function isAtRest(): boolean {
  const { activeElement } = document;

  return (
    !activeElement ||
    activeElement === document.body ||
    activeElement.closest(OVERLAYS) !== null ||
    (activeElement !== last && activeElement.matches(PASSING))
  );
}

export function goBackOr(otherwise: (last: HTMLElement | null) => void): void {
  if (isAtRest() && !focusOn(last?.isConnected ? last : null)) {
    otherwise(last);
  }
}

export function followPlace(): void {
  document.addEventListener("focusin", ({ target }) => {
    const isPlace = target instanceof HTMLElement && !(target instanceof HTMLIFrameElement);

    const isPassed = isPlace && !isByKey && target.matches(PASSING);

    if (isPlace && !isPassed && !target.closest(OVERLAYS)) {
      last = target;
    }
  });

  document.addEventListener("keydown", () => (isByKey = true), true);
  document.addEventListener("pointerdown", () => (isByKey = false), true);
}
