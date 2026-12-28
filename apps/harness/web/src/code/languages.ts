export const bundledLanguages = {
  bash: () => import("@shikijs/langs/bash"),
  csharp: () => import("@shikijs/langs/csharp"),
  css: () => import("@shikijs/langs/css"),
  diff: () => import("@shikijs/langs/diff"),
  go: () => import("@shikijs/langs/go"),
  html: () => import("@shikijs/langs/html"),
  javascript: () => import("@shikijs/langs/javascript"),
  json: () => import("@shikijs/langs/json"),
  markdown: () => import("@shikijs/langs/markdown"),
  python: () => import("@shikijs/langs/python"),
  rust: () => import("@shikijs/langs/rust"),
  sql: () => import("@shikijs/langs/sql"),
  toml: () => import("@shikijs/langs/toml"),
  tsx: () => import("@shikijs/langs/tsx"),
  typescript: () => import("@shikijs/langs/typescript"),
  yaml: () => import("@shikijs/langs/yaml"),
};

export type Language = keyof typeof bundledLanguages;

const OTHER_NAMES: Record<Language, string> = {
  bash: "sh zsh shell shellscript console",
  csharp: "cs csx c#",
  css: "",
  diff: "patch",
  go: "golang",
  html: "htm",
  javascript: "js mjs cjs jsx",
  json: "jsonc",
  markdown: "md",
  python: "py pyi python3",
  rust: "rs",
  sql: "",
  toml: "cargo.lock",
  tsx: "",
  typescript: "ts mts cts",
  yaml: "yml",
};

const NAMES = new Map(
  (Object.entries(OTHER_NAMES) as [Language, string][]).flatMap(([language, others]) =>
    [language, ...others.split(" ")].map((name): [string, Language] => [name, language]),
  ),
);

export function languageOf(name: string): Language | undefined {
  const file = name.trim().toLowerCase().split(/[\\/]/).at(-1) ?? "";
  const extension = file.split(".").at(-1) ?? "";

  return file === "" ? undefined : (NAMES.get(file) ?? NAMES.get(extension));
}

export function languageOfFence(info: string): Language | undefined {
  return languageOf(info.trim().split(/[\s,{:]/)[0] ?? "");
}
