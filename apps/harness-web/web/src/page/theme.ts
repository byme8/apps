import type { Shade } from "./appearance";

export type Theme = { appearance: Shade; variables: Record<string, string> };

const SAME = [
  "--background",
  "--foreground",
  "--muted",
  "--muted-foreground",
  "--card",
  "--card-foreground",
  "--popover",
  "--popover-foreground",
  "--secondary",
  "--secondary-foreground",
  "--border",
  "--input",
  "--ring",
  "--primary",
  "--primary-foreground",
  "--destructive",
  "--destructive-foreground",
  "--warning",
  "--success",
  "--info",
  "--font-sans",
  "--font-mono",
];

const CHARTS: Record<Shade, string[]> = {
  light: ["#0d9488", "#d97706", "#9333ea", "#e11d48", "#65a30d"],
  dark: ["#2dd4bf", "#fbbf24", "#c084fc", "#fb7185", "#a3e635"],
};

function valuesOf(shade: Shade): CSSStyleDeclaration {
  const root = document.documentElement;

  root.classList.toggle("dark", shade === "dark");

  return getComputedStyle(root);
}

export function themeOf(shade: Shade): Theme {
  const styles = valuesOf(shade);
  const value = (name: string): string => styles.getPropertyValue(name).trim();
  const variables = Object.fromEntries(SAME.map((name) => [name, value(name)]));

  const charts = CHARTS[shade].map((color, at): [string, string] => [
    `--chart-${String(at + 2)}`,
    color,
  ]);

  return {
    appearance: shade,
    variables: {
      ...variables,
      "--accent": value("--accent-brand"),
      "--accent-foreground": value("--primary-foreground"),
      "--accent-surface": value("--accent"),
      "--chart-1": value("--accent-brand"),
      ...Object.fromEntries(charts),
      "--radius": value("--radius-card"),
    },
  };
}

export function firstAddress(address: string, shade: Shade, isLarge: boolean): string {
  const theme = { ...themeOf(shade), large: isLarge };

  return `${address}#${encodeURIComponent(JSON.stringify(theme))}`;
}
