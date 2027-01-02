import { join } from "node:path";

import { WORKSPACE_ROOT } from "../../../tools/app-config";
import { config } from "./cargo-args";
import { formatted } from "./formatted";
import { argbOf, channels, hexOf, type Tokens } from "./theme-colors";
import { type Colors, kotlinTheme } from "./theme-kotlin";
import type { Written } from "./types-gen";

type Mode = "light" | "dark";
type Size = "text" | "space" | "radius" | "stroke";
type Kit = Record<Mode | Size | `syntax_${Mode}` | `diff_${Mode}`, Tokens>;

const THEME = join(WORKSPACE_ROOT, "packages", "ui-kit-web", "src", "theme.css");

const COLORS: Record<string, string> = {
  background: "canvas",
  foreground: "text",
  "foreground-strong": "text_strong",
  card: "panel",
  "card-foreground": "text",
  popover: "popover",
  "popover-foreground": "text",
  secondary: "raised",
  "secondary-foreground": "text",
  muted: "raised",
  "muted-foreground": "text_dim",
  accent: "select",
  "accent-foreground": "text",
  "accent-brand": "accent",
  primary: "primary",
  "primary-foreground": "on_fill",
  destructive: "danger",
  "destructive-foreground": "danger_text",
  stop: "stop",
  warning: "modified",
  success: "success",
  info: "accent",
  asking: "asking",
  border: "line",
  input: "control_line",
  ring: "accent",
  control: "control",
  "control-hover": "control_hover",
  selection: "select_text",
};

const SYNTAX: Record<string, string> = {
  keyword: "keyword",
  function: "function",
  string: "string",
  "string-expression": "string",
  constant: "constant",
  comment: "comment",
  parameter: "parameter",
  punctuation: "punctuation",
};

const OF_PALETTE: Record<string, string> = {
  "token-link": "accent-brand",
  "token-inserted": "success",
  "token-deleted": "destructive-foreground",
  "token-changed": "warning",
  foreground: "foreground",
  background: "background",
  "addition-color-override": "success",
  "deletion-color-override": "destructive-foreground",
};

const SIDES = { addition: "success", deletion: "destructive" };

const TERMINAL_BASE = [
  "line_strong",
  "danger_text",
  "string",
  "attribute",
  "function",
  "keyword",
  "ty",
  "text",
];

const TERMINAL_OWN: Record<string, string> = { 8: "text_dim", 15: "text_strong" };
const TERMINAL_CURSOR = "text_strong";
const TERMINAL_SELECTION = "select_text";
const BRIGHT_MIX = 0.25;

const DIFF_FONT = [
  "  --diffs-font-family: var(--font-mono);",
  "  --diffs-font-size: var(--text-monospace);",
  "  --diffs-line-height: var(--text-line-body);",
];

const SIZES: Size[] = ["text", "space", "radius", "stroke"];

function kit(): Kit {
  const printed = Bun.spawnSync(
    ["cargo", "run", "-q", "-p", "ui-kit-gpui", "--example", "tokens"],
    {
      cwd: WORKSPACE_ROOT,
      stderr: "inherit",
    },
  );

  if (printed.exitCode !== 0) {
    throw new Error("the kit did not print its tokens");
  }

  return JSON.parse(printed.stdout.toString()) as Kit;
}

function named(names: Record<string, string>, colors: Tokens, prefix = "--"): string[] {
  return Object.entries(names).map(([name, token]) => {
    const value = colors[token];

    if (value === undefined) {
      throw new Error(`the kit has no colour ${token}`);
    }

    return `  ${prefix}${name}: ${value};`;
  });
}

function share(tokens: Tokens, name: string): string {
  const value = tokens[name];

  if (typeof value !== "number") {
    throw new Error(`the kit has no fill ${name}`);
  }

  return `${Math.round(value * 100)}%`;
}

function diffColors(syntax: Tokens, fills: Tokens): string[] {
  const line = share(fills, "line");
  const word = share(fills, "word");

  return [
    ...named(SYNTAX, syntax, "--diffs-token-"),
    ...Object.entries(OF_PALETTE).map(([name, color]) => `  --diffs-${name}: var(--${color});`),
    ...Object.entries(SIDES).flatMap(([side, color]) => {
      const name = `  --diffs-bg-${side}`;
      const mix = `color-mix(in srgb, var(--${color})`;

      return [
        `${name}-override: ${mix} ${line}, var(--background));`,
        `${name}-emphasis-override: ${mix} ${word}, transparent);`,
      ];
    }),
  ];
}

function terminalColor(tokens: Tokens, index: number): string {
  const own = TERMINAL_OWN[index] ?? (index < 8 ? TERMINAL_BASE[index] : undefined);

  if (own) {
    return hexOf(channels(tokens, own));
  }

  const strong = channels(tokens, "text_strong");
  const base = channels(tokens, TERMINAL_BASE[index - 8] ?? "");

  return hexOf(base.map((part, at) => part + ((strong[at] ?? part) - part) * BRIGHT_MIX));
}

function terminalColors(colors: Tokens, syntax: Tokens): string[] {
  const tokens = { ...syntax, ...colors };

  return [
    ...Array.from({ length: 16 }, (_, at) => `  --terminal-${at}: ${terminalColor(tokens, at)};`),
    `  --terminal-cursor: ${hexOf(channels(tokens, TERMINAL_CURSOR))};`,
    `  --terminal-selection: ${hexOf(channels(tokens, TERMINAL_SELECTION))};`,
  ];
}

function palette(tokens: Kit, mode: Mode): string[] {
  return [
    ...named(COLORS, tokens[mode]),
    ...diffColors(tokens[`syntax_${mode}`], tokens[`diff_${mode}`]),
    ...terminalColors(tokens[mode], tokens[`syntax_${mode}`]),
  ];
}

function sizes(tokens: Kit): string[] {
  return SIZES.flatMap((group) =>
    Object.entries(tokens[group]).map(
      ([name, value]) => `  --${group}-${name.replaceAll("_", "-")}: ${value}px;`,
    ),
  );
}

function themeCss(tokens: Kit): string {
  const light = [":root {", ...sizes(tokens), ...DIFF_FONT, ...palette(tokens, "light"), "}"];
  const dark = [".dark {", ...palette(tokens, "dark"), "}"];

  return formatted([...light, "", ...dark, ""].join("\n"), THEME);
}

function colorsOf(tokens: Kit, mode: Mode): Colors {
  const named = Object.entries(COLORS);

  return Object.fromEntries(named.map(([name, token]) => [name, argbOf(tokens[mode], token)]));
}

function inCss(css: string): Tokens {
  return Object.fromEntries([...css.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]));
}

function checkSame(colors: Colors, css: string | undefined): void {
  const written = inCss(css ?? "");

  for (const [name, argb] of Object.entries(colors)) {
    if (argbOf(written, name).join() !== argb.join()) {
      throw new Error(`the colour ${name} differs between theme.css and the Kotlin theme`);
    }
  }
}

export function themeFiles(): Written[] {
  const tokens = kit();
  const css = themeCss(tokens);
  const [onLight, onDark] = css.split(".dark {");
  const light = colorsOf(tokens, "light");
  const dark = colorsOf(tokens, "dark");

  checkSame(light, onLight);
  checkSame(dark, onDark);

  const measures = Object.fromEntries(
    SIZES.map((group) => [group, tokens[group] as Record<string, number>]),
  );

  return [{ file: THEME, text: css }, ...kotlinTheme({ light, dark, sizes: measures })];
}

if (import.meta.main) {
  for (const { file, text } of themeFiles()) {
    await Bun.write(file, text);
    console.log(file);
  }
}
