type Pressed = Pick<KeyboardEvent, "key" | "code" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;

export type For = "copy" | "paste" | "app" | "shell";

const ESCAPE = "\u001b";
const TYPED_IN_LATIN = /^[ -~]$/;
const NUMBERED: Record<string, number> = { Insert: 2, PageUp: 5, PageDown: 6 };

const CONTROL: Record<string, number> = {
  " ": 0x00,
  "@": 0x00,
  "2": 0x00,
  "[": 0x1b,
  "3": 0x1b,
  "\\": 0x1c,
  "4": 0x1c,
  "]": 0x1d,
  "5": 0x1d,
  "^": 0x1e,
  "6": 0x1e,
  _: 0x1f,
  "7": 0x1f,
  "/": 0x1f,
  "-": 0x1f,
  "8": 0x7f,
};

function letterOf({ key, code }: Pressed): string {
  const letter = TYPED_IN_LATIN.test(key) ? key : code.replace(/^(Key|Digit)/, "");

  return letter.toLowerCase();
}

function byCommand(pressed: Pressed): For {
  const isPlain = !pressed.shiftKey && !pressed.altKey && !pressed.ctrlKey;

  return isPlain && letterOf(pressed) === "c" ? "copy" : "app";
}

function byControl(pressed: Pressed, hasSelection: boolean): For {
  const { key, shiftKey, code } = pressed;

  if (key === "Insert") {
    return shiftKey ? "shell" : "copy";
  }

  if (!shiftKey && (key === "`" || code === "Backquote")) {
    return "app";
  }

  const letter = letterOf(pressed);

  if (letter === "v") {
    return "paste";
  }

  return letter === "c" && (shiftKey || hasSelection) ? "copy" : "shell";
}

export function keyOf(pressed: Pressed, hasSelection: boolean): For {
  if (pressed.metaKey) {
    return byCommand(pressed);
  }

  if (pressed.altKey) {
    return "shell";
  }

  if (pressed.ctrlKey) {
    return byControl(pressed, hasSelection);
  }

  return pressed.shiftKey && pressed.key === "Insert" ? "paste" : "shell";
}

function controlOf(pressed: Pressed): number | undefined {
  const letter = letterOf(pressed);

  return /^[a-z]$/.test(letter) ? letter.charCodeAt(0) - 96 : CONTROL[letter];
}

export function escapeOf(pressed: Pressed): string | null {
  const { key, altKey, ctrlKey, shiftKey } = pressed;
  const number = NUMBERED[key];
  const code = 1 + Number(shiftKey) + 2 * Number(altKey) + 4 * Number(ctrlKey);

  if (number !== undefined && code > 1) {
    return `${ESCAPE}[${number};${code}~`;
  }

  const control = ctrlKey && [...key].length === 1 ? controlOf(pressed) : undefined;

  return control === undefined ? null : (altKey ? ESCAPE : "") + String.fromCharCode(control);
}
