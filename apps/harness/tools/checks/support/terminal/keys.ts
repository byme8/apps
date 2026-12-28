const LETTERS = "abdefghiklmnopqrstuwxyz";

const NAMED: Record<string, string> = {
  Escape: "^[",
  Tab: "^I",
  "Shift+Tab": "^[[Z",
  Enter: "^M",
  "Alt+Enter": "^[^M",
  Backspace: "^?",
  "Alt+Backspace": "^[^?",
  "Control+Backspace": "^H",
  Delete: "^[[3~",
  "Shift+Delete": "^[[3;2~",
  Insert: "^[[2~",
  "Alt+Insert": "^[[2;3~",
  "Control+Space": "^@",
  "Alt+Space": "^[ ",
};

const MOVING: Record<string, string> = {
  ArrowUp: "A",
  ArrowDown: "B",
  ArrowRight: "C",
  ArrowLeft: "D",
  Home: "H",
  End: "F",
  F1: "P",
  F2: "Q",
  F3: "R",
  F4: "S",
};

const NUMBERED: Record<string, number> = {
  PageUp: 5,
  PageDown: 6,
  F5: 15,
  F6: 17,
  F7: 18,
  F8: 19,
  F9: 20,
  F10: 21,
  F11: 23,
  F12: 24,
};

const SIGNS: Record<string, string> = {
  "Control+j": "",
  "Control+[": "^[",
  "Control+\\": "^\\",
  "Control+]": "^]",
  "Control+/": "^_",
  "Control+2": "^@",
  "Control+6": "^^",
  "Control+8": "^?",
  "Control+Alt+a": "^[^A",
  "Control+Shift+a": "^A",
  "Alt+Shift+X": "^[X",
  "Alt+1": "^[1",
};

const MODIFIERS: Record<string, number> = { "Shift+": 2, "Alt+": 3, "Control+": 5 };

function withModifiers(key: string, of: (code: number) => string): [string, string][] {
  return Object.entries(MODIFIERS).map(([name, code]) => [`${name}${key}`, of(code)]);
}

function moving(): [string, string][] {
  return Object.entries(MOVING).flatMap(([key, end]) => {
    const plain = key.startsWith("F") ? `^[O${end}` : `^[[${end}`;

    return [[key, plain], ...withModifiers(key, (code) => `^[[1;${code}${end}`)];
  });
}

function numbered(): [string, string][] {
  return Object.entries(NUMBERED).flatMap(([key, number]) => {
    return [[key, `^[[${number}~`], ...withModifiers(key, (code) => `^[[${number};${code}~`)];
  });
}

function letters(): [string, string][] {
  return [...LETTERS].flatMap((letter) => [
    [`Control+${letter}`, `^${letter.toUpperCase()}`],
    [`Alt+${letter}`, `^[${letter}`],
  ]);
}

export const KEYS: [string, string][] = [
  ...Object.entries(NAMED),
  ...moving(),
  ...numbered(),
  ...letters(),
  ...Object.entries(SIGNS),
];
