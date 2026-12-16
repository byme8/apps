import { copyFileSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { WORKSPACE_ROOT } from "./app-config";

const OUT = join(WORKSPACE_ROOT, "crates", "ui-kit-gpui", "assets", "file-icons");
const REPOSITORY = "https://github.com/miguelsolorio/vscode-symbols";

const LANGUAGE_EXTENSIONS: Record<string, string[]> = {
  bat: ["cmd"],
  c: ["h"],
  cpp: ["hpp", "hh", "hxx", "cc", "cxx", "c++", "ipp", "inl"],
  csharp: ["csx", "cake"],
  css: ["css"],
  dockerfile: ["containerfile"],
  go: ["go"],
  html: ["htm", "xhtml", "shtml"],
  ignore: ["gitignore_global", "npmignore", "dockerignore"],
  java: ["jav"],
  javascript: ["es6", "jsm", "pac"],
  json: ["jsonc", "json5", "webmanifest", "har"],
  makefile: ["mk", "mak"],
  markdown: ["markdown", "mkd", "mdown", "mdwn", "mkdn"],
  perl: ["pl", "pm", "pod", "t", "psgi"],
  php: ["php", "php4", "php5", "phtml", "ctp"],
  plaintext: ["log"],
  powershell: ["psm1", "psd1", "pssc", "psrc"],
  properties: ["ini", "cfg", "conf", "properties", "directory", "gitattributes", "gitconfig", "editorconfig"],
  python: ["pyw", "pyi", "rpy", "gyp", "gypi"],
  ruby: ["rbx", "rjs", "gemspec", "rake", "ru", "erb", "podspec", "rbi"],
  rust: ["rs"],
  shellscript: ["zsh", "ksh", "csh", "bashrc", "zshrc", "profile", "ebuild"],
  sql: ["dsql"],
  typescript: ["cts", "mts"],
  vb: ["vb", "brs", "vbs", "bas", "vba"],
  vue: ["vue"],
  xml: ["xsd", "ascx", "atom", "axml", "bpmn", "csproj", "dtd", "fxml", "nuspec", "plist", "props", "resx", "targets", "vcxproj", "xaml", "xlf", "xliff", "xul"],
  yaml: ["eyaml", "eyml", "cff"],
};

type Theme = {
  iconDefinitions: Record<string, { iconPath: string }>;
  file: string;
  folder: string;
  folderExpanded?: string;
  fileExtensions?: Record<string, string>;
  fileNames?: Record<string, string>;
  folderNames?: Record<string, string>;
  folderNamesExpanded?: Record<string, string>;
  languageIds?: Record<string, string>;
  light?: unknown;
};

function lowered(map: Record<string, string> | undefined): Map<string, string> {
  const out = new Map<string, string>();
  for (const [key, id] of Object.entries(map ?? {})) {
    const k = key.toLowerCase();
    if (!out.has(k)) out.set(k, id);
  }
  return out;
}

function main() {
  const [source, tag, commit] = process.argv.slice(2);
  if (!source || !tag || !commit) {
    throw new Error("usage: bun tools/file-icons-gen.ts <unpacked release dir> <tag> <commit>");
  }
  const root = resolve(source);
  const theme: Theme = JSON.parse(readFileSync(join(root, "src", "symbol-icon-theme.json"), "utf8"));
  if (theme.light) throw new Error("the theme has light overrides; teach the generator and the kit to emit them");

  const extensions = lowered(theme.fileExtensions);
  for (const [language, id] of Object.entries(theme.languageIds ?? {})) {
    for (const ext of LANGUAGE_EXTENSIONS[language] ?? []) {
      if (!extensions.has(ext) && theme.iconDefinitions[id]) extensions.set(ext, id);
    }
  }
  const tables: [string, Map<string, string>][] = [
    ["name", lowered(theme.fileNames)],
    ["ext", extensions],
    ["dir", lowered(theme.folderNames)],
    ["dir-open", lowered(theme.folderNamesExpanded)],
  ];
  const defaults: [string, string | undefined][] = [
    ["file", theme.file],
    ["folder", theme.folder],
    ["folder-open", theme.folderExpanded],
  ];

  const used = new Set<string>();
  const lines: string[] = [];
  for (const [kind, id] of defaults) {
    if (!id) continue;
    used.add(id);
    lines.push(`${kind}\t\t${id}`);
  }
  for (const [kind, map] of tables) {
    for (const key of [...map.keys()].sort()) {
      const id = map.get(key) as string;
      if (!theme.iconDefinitions[id]) {
        console.warn(`skipped: ${kind} ${key} names unknown icon ${id}`);
        continue;
      }
      if (/[\t\n]/.test(key)) throw new Error(`${kind} key ${JSON.stringify(key)} holds a tab or newline`);
      used.add(id);
      lines.push(`${kind}\t${key}\t${id}`);
    }
  }

  rmSync(OUT, { recursive: true, force: true });
  mkdirSync(OUT, { recursive: true });
  let bytes = 0;
  for (const id of [...used].sort()) {
    const from = join(root, "src", theme.iconDefinitions[id].iconPath);
    const to = join(OUT, `${id}.svg`);
    copyFileSync(from, to);
    bytes += readFileSync(to).length;
  }
  writeFileSync(join(OUT, "map.txt"), `${lines.join("\n")}\n`);
  copyFileSync(join(root, "LICENSE"), join(OUT, "LICENSE"));
  writeFileSync(
    join(OUT, "SOURCE.txt"),
    [
      `VS Code Symbols by Miguel Solorio (MIT), ${REPOSITORY}`,
      `Tag ${tag}, commit ${commit}.`,
      "map.txt and the SVGs are generated from src/symbol-icon-theme.json by tools/file-icons-gen.ts;",
      "only the icons the mapping references are kept. The theme has no light overrides.",
      "",
    ].join("\n"),
  );
  const count = readdirSync(OUT).filter((f) => f.endsWith(".svg")).length;
  console.log(`${count} icons, ${bytes} bytes of SVG, ${lines.length} mapping lines`);
}

main();
