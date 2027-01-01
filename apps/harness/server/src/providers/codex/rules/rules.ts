import { realpath } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

import type { CodexConfig } from "../link/types";
import { type RuleFile, fileAt, firstOf, hasAny, withParents } from "./files";
import { type Rule, importsOf, withImports } from "./imports";

type Given = {
  developerInstructions?: string;
  config: { project_doc_fallback_filenames: string[]; project_doc_max_bytes?: number };
};

const AGENTS = "AGENTS.md";
const CLAUDE = "CLAUDE.md";
const OF_CODEX = ["AGENTS.override.md", AGENTS];
const ROOT_MARKERS = [".git"];
const SIZE_LIMIT = 32 * 1024;

const ABOUT_RULES =
  "The user and the project gave the following rules as files. Follow them as you follow " +
  "AGENTS.md. Where two differ, the project's own count before those of the folders above it, " +
  "and those before the user's rules for all projects.";

async function foldersOf(folder: string, markers: string[]) {
  const all = withParents(folder);
  const marked = await Promise.all(all.map((parent) => hasAny(parent, markers)));
  const root = Math.max(marked.indexOf(true), 0);

  return {
    root: all[root] ?? folder,
    inside: all.slice(0, root + 1).reverse(),
    above: all.slice(root + 1, -1).reverse(),
  };
}

async function filesIn(folders: string[], names: string[]): Promise<RuleFile[]> {
  const found = await Promise.all(folders.map((folder) => firstOf(folder, names)));

  return found.filter((file) => file !== undefined);
}

function sectionOf({ path, text }: Rule): string {
  return `Contents of ${path}:\n\n${text.trim()}`;
}

export async function rulesFor(folder: string, config: CodexConfig): Promise<Given> {
  const own = config.project_doc_fallback_filenames ?? [];
  const fallbacks = [...new Set([...own, CLAUDE])];
  const places = await foldersOf(folder, config.project_root_markers ?? ROOT_MARKERS);
  const loaded = await filesIn(places.inside, [...OF_CODEX, ...fallbacks]);
  const above = await filesIn(places.above, [AGENTS, CLAUDE]);
  const ofUser = await fileAt(join(homedir(), ".claude", CLAUDE));
  const given = new Set(loaded.map(({ real }) => real));
  const rules: Rule[] = ofUser ? await withImports(ofUser, { given }) : [];

  for (const file of above) {
    const border = await realpath(dirname(file.path));

    rules.push(...(await withImports(file, { given, border })));
  }

  const border = await realpath(places.root);

  for (const file of loaded) {
    rules.push(...(await importsOf(file, { given, border })));
  }

  const written = config.developer_instructions?.trim();
  const sections = rules.length > 0 ? [ABOUT_RULES, ...rules.map(sectionOf)] : [];
  const instructions = [...(written ? [written] : []), ...sections].join("\n\n");
  const size = loaded.reduce((sum, file) => sum + file.size, 0);
  const limit = config.project_doc_max_bytes ?? SIZE_LIMIT;

  return {
    ...(instructions ? { developerInstructions: instructions } : {}),
    config: {
      project_doc_fallback_filenames: fallbacks,
      ...(limit > 0 && size > limit ? { project_doc_max_bytes: size } : {}),
    },
  };
}
