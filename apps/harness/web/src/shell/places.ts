import { focusOn, goBackOr } from "@nobs/ui-kit-web/place";

const TYPED_IN = "main textarea";
const ROW = '[role="tree"] [tabindex="0"]';
const IN_SIDEBAR = "[data-sidebar] button:not(:disabled)";

function find(place: string): HTMLElement | null {
  return document.querySelector<HTMLElement>(place);
}

export function isNowhere(): boolean {
  const { activeElement } = document;

  return !activeElement || activeElement === document.body || !activeElement.checkVisibility();
}

export function focusMessage(): void {
  const field = find(TYPED_IN);

  if (!field?.checkVisibility() || !focusOn(field)) {
    focusOn(find("[data-home]"));
  }
}

export function focusList(): void {
  if (!focusOn(find(ROW))) {
    focusOn(find(IN_SIDEBAR));
  }
}

export function isInSidebar(place: Element | null = document.activeElement): boolean {
  return !!place?.closest("[data-sidebar]");
}

export function goBack(): void {
  goBackOr((last) => {
    if (last?.dataset.row !== undefined) {
      focusList();
    } else {
      focusMessage();
    }
  });
}
