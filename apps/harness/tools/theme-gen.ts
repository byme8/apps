import { join } from "node:path";

import { WORKSPACE_ROOT } from "../../../tools/app-config";
import { config } from "./cargo-args";
import { formatted } from "./formatted";

type Tokens = Record<string, string | number>;
type Mode = "light" | "dark";
type Size = "text" | "space" | "radius" | "stroke";
type Kit = Record<Mode | Size | `syntax_${Mode}` | `diff_${Mode}`, Tokens>;

export const THEME = join(WORKSPACE_ROOT, "packages", "ui-kit-web", "src", "theme.css");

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

function channels(tokens: Tokens, name: string): number[] {
  const value = String(tokens[name]);
  const hex = value.startsWith("#") ? (value.slice(1).match(/../g) ?? []) : null;

  const listed = value.match(/[\d.]+/g) ?? [];
  const numbers = listed.map((part, at) => Number(part) * (at === 3 ? 255 : 1));
  const parts = hex?.map((part) => parseInt(part, 16)) ?? numbers;

  if (parts.length < 3 || parts.some(Number.isNaN)) {
    throw new Error(`the kit has no colour ${name}`);
  }

  return parts;
}

function hexOf(parts: number[]): string {
  return `#${parts.map((part) => Math.round(part).toString(16).padStart(2, "0")).join("")}`;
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

export function themeCss(): string {
  const tokens = kit();
  const light = [":root {", ...sizes(tokens), ...DIFF_FONT, ...palette(tokens, "light"), "}"];
  const dark = [".dark {", ...palette(tokens, "dark"), "}"];

  return formatted([...light, "", ...dark, ""].join("\n"), THEME);
}

if (import.meta.main) {
  await Bun.write(THEME, themeCss());
  console.log(THEME);
}
