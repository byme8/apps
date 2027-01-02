import type { Argb } from "./theme-kotlin";

export type Tokens = Record<string, string | number>;

export function channels(tokens: Tokens, name: string): number[] {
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

export function hexOf(parts: number[]): string {
  return `#${parts.map((part) => Math.round(part).toString(16).padStart(2, "0")).join("")}`;
}

export function argbOf(tokens: Tokens, name: string): Argb {
  const [red = 0, green = 0, blue = 0, alpha = 255] = channels(tokens, name);

  return [alpha, red, green, blue];
}
