import type { ITheme } from "@xterm/xterm";

const NAMES = [
  "black",
  "red",
  "green",
  "yellow",
  "blue",
  "magenta",
  "cyan",
  "white",
  "brightBlack",
  "brightRed",
  "brightGreen",
  "brightYellow",
  "brightBlue",
  "brightMagenta",
  "brightCyan",
  "brightWhite",
] as const;

export function coloursOf(style: Pick<CSSStyleDeclaration, "getPropertyValue">): ITheme {
  const of = (name: string): string => style.getPropertyValue(`--${name}`).trim();
  const ansi = NAMES.map((name, index) => [name, of(`terminal-${index}`)]);

  return {
    ...(Object.fromEntries(ansi) as ITheme),
    background: of("background"),
    foreground: of("foreground"),
    cursor: of("terminal-cursor"),
    cursorAccent: of("background"),
    selectionBackground: of("terminal-selection"),
  };
}
