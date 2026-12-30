const PRESSED = "button, a[href], [role='button'], [role='link'], label, summary";
const TAKES_FOCUS = "[role='treeitem']";
const FIELDS = "input:not([type='checkbox'], [type='radio']), textarea, select";

function leadsToField(pressed: Element, target: Element): boolean {
  const field = pressed instanceof HTMLLabelElement ? pressed.control : null;

  return target.matches(FIELDS) || (field?.matches(FIELDS) ?? false);
}

function takesNoFocus({ target }: MouseEvent): boolean {
  if (!(target instanceof Element)) {
    return false;
  }

  const pressed = target.closest(PRESSED);

  return pressed !== null && !pressed.matches(TAKES_FOCUS) && !leadsToField(pressed, target);
}

export function keepFocusOnPress(): void {
  document.addEventListener("mousedown", (event) => {
    const isInFrame = document.activeElement instanceof HTMLIFrameElement;

    if (event.button === 0 && !isInFrame && takesNoFocus(event)) {
      event.preventDefault();
    }
  });
}
