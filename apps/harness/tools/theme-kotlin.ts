import { join } from "node:path";

import { WORKSPACE_ROOT } from "../../../tools/app-config";

export type Argb = number[];
export type Colors = Record<string, Argb>;
export type Sizes = Record<string, Record<string, number>>;
type Made = { file: string; text: string };
type Theme = { light: Colors; dark: Colors; sizes: Sizes };

const MAIN = join(WORKSPACE_ROOT, "packages", "ui-kit-compose", "src", "main");
const TOKENS = join(MAIN, "kotlin", "os", "a", "kit", "theme", "Tokens.kt");
const WINDOW_COLORS = ["background"];

const UNITS: Record<string, { object: string; unit: string }> = {
  text: { object: "TextSize", unit: "sp" },
  space: { object: "Space", unit: "dp" },
  radius: { object: "Radius", unit: "dp" },
  stroke: { object: "Stroke", unit: "dp" },
};

const IMPORTS = [
  "androidx.compose.runtime.Immutable",
  "androidx.compose.ui.graphics.Color",
  "androidx.compose.ui.unit.dp",
  "androidx.compose.ui.unit.sp",
];

function words(name: string): string[] {
  return name.split(/[-_]/).map((word) => word.slice(0, 1).toUpperCase() + word.slice(1));
}

function memberOf(name: string): string {
  const [first = "", ...rest] = words(name);

  return [first.toLowerCase(), ...rest].join("");
}

function hex(argb: Argb): string {
  return argb
    .map((part) => Math.round(part).toString(16).padStart(2, "0"))
    .join("")
    .toUpperCase();
}

function paletteOf(name: string, colors: Colors): string[] {
  const members = Object.entries(colors).map(
    ([color, argb]) => `    ${memberOf(color)} = Color(0x${hex(argb)}),`,
  );

  return [`internal val ${name} = Palette(`, ...members, ")", ""];
}

function sizesOf(group: string, sizes: Record<string, number>): string[] {
  const { object, unit } = UNITS[group] ?? { object: group, unit: "dp" };

  const members = Object.entries(sizes).map(
    ([name, size]) => `    val ${words(name).join("")} = ${size}.${unit}`,
  );

  return [`object ${object} {`, ...members, "}", ""];
}

function tokens({ light, dark, sizes }: Theme): string {
  const fields = Object.keys(light).map((name) => `    val ${memberOf(name)}: Color,`);

  return [
    "package os.a.kit.theme",
    "",
    ...IMPORTS.map((name) => `import ${name}`),
    "",
    "@Immutable",
    "class Palette(",
    ...fields,
    ")",
    "",
    ...paletteOf("LightPalette", light),
    ...paletteOf("DarkPalette", dark),
    ...Object.entries(sizes).flatMap(([group, members]) => sizesOf(group, members)),
  ].join("\n");
}

function resources(colors: Colors): string {
  const lines = WINDOW_COLORS.map((name) => {
    const argb = colors[name];

    if (!argb) {
      throw new Error(`the theme has no colour ${name}`);
    }

    return `    <color name="kit_${name}">#${hex(argb)}</color>`;
  });

  return [
    '<?xml version="1.0" encoding="utf-8"?>',
    "<resources>",
    ...lines,
    "</resources>",
    "",
  ].join("\n");
}

export function kotlinTheme(theme: Theme): Made[] {
  return [
    { file: TOKENS, text: tokens(theme) },
    { file: join(MAIN, "res", "values", "colors.xml"), text: resources(theme.light) },
    { file: join(MAIN, "res", "values-night", "colors.xml"), text: resources(theme.dark) },
  ];
}
