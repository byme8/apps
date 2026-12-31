import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";

import { resolveSettings } from "@anthropic-ai/claude-agent-sdk";

import { type Matching, covering } from "./patterns";
import { isInside, ownFolder, spellings, under } from "./places";
import { type Source, maySettle } from "./trust";

type Kind = "allow" | "ask" | "deny";
type Rule = { tool: string; pattern: string | undefined };
type Anchored = { folder: string; patterns: string[] };
type Test = (path: string) => boolean;
type From = { source: Source; folder: string; folders: string[]; kind: Kind };

export type Places = { folder: string; cwd: string };
export type Edited = { paths: string[]; creates: boolean };

const RULE = /^(\w+)(?:\((.*)\))?$/s;
const GLOB = /[*?[\\]/;
const IGNORES_CASE = process.platform === "darwin" || process.platform === "win32";
const EVERYTHING = new Set([undefined, "", "*", "**"]);

function rulesOf(source: Source, kind: Kind): Rule[] {
  return (source.settings.permissions?.[kind] ?? []).flatMap((rule) => {
    const [, tool, pattern] = RULE.exec(rule.trim()) ?? [];

    return tool === undefined ? [] : [{ tool, pattern }];
  });
}

function atBase(base: string, pattern: string): Anchored {
  const parts = pattern.split("/").filter((part) => part !== "");
  const end = pattern.endsWith("/") ? "/" : "";
  const found = parts.findIndex((part) => GLOB.test(part));
  const plain = parts.slice(0, found < 0 ? -1 : Math.min(found, parts.length - 1));

  return {
    folder: resolve(base, ...plain),
    patterns: [`/${parts.slice(plain.length).join("/")}${end}`],
  };
}

function baseOf({ source, folder }: From): string {
  switch (source.source) {
    case "user":
      return ownFolder();
    case "project":
    case "local":
      return folder;
    default:
      return source.path ? dirname(source.path) : folder;
  }
}

function anchoredOf(pattern: string, from: From): Anchored | undefined {
  if (pattern.startsWith("//")) {
    return atBase("/", pattern.slice(2));
  }

  if (pattern.startsWith("~/")) {
    return atBase(homedir(), pattern.slice(2));
  }

  if (pattern.startsWith("/")) {
    return atBase(baseOf(from), pattern.slice(1));
  }

  return pattern.startsWith("../") ? atBase(from.folders[0] ?? from.folder, pattern) : undefined;
}

function groupsOf(rules: Rule[], from: From): Anchored[] {
  const patterns = rules.flatMap(({ pattern }) => (pattern === undefined ? [] : [pattern]));
  const fixed = patterns.flatMap((pattern) => anchoredOf(pattern, from) ?? []);
  const loose = patterns.filter((pattern) => !anchoredOf(pattern, from));
  const kept = loose.filter((pattern) => !pattern.startsWith("!"));

  return [
    ...fixed,
    ...from.folders.map((folder, at) => ({ folder, patterns: at === 0 ? loose : kept })),
  ];
}

function coveredBy(rules: Rule[], from: From): Test {
  const isAllow = from.kind === "allow";
  const matching: Matching = { atAnyDepth: !isAllow, ignoresCase: !isAllow && IGNORES_CASE };

  const places = groupsOf(rules, from).flatMap(({ folder, patterns }) => {
    const isMatch = covering(patterns, matching);

    return spellings(folder).map((spelled) => ({ spelled, isMatch }));
  });

  return (path) =>
    places.some(({ spelled, isMatch }) => {
      const inside = under(spelled, path);

      return inside !== undefined && isMatch(inside);
    });
}

type Known = {
  sources: Source[];
  trusted: Source[];
  places: Places;
  folders: string[];
  isPartial: boolean;
  loaded: string[] | undefined;
};

export class EditRules {
  private readonly sources: Source[];
  private readonly trusted: Source[];
  private readonly places: Places;
  readonly folders: string[];
  readonly isPartial: boolean;
  readonly loaded: string[] | undefined;

  private constructor({ sources, trusted, places, folders, isPartial, loaded }: Known) {
    this.sources = sources;
    this.trusted = trusted;
    this.places = places;
    this.folders = folders;
    this.isPartial = isPartial;
    this.loaded = loaded;
  }

  static async read(places: Places): Promise<EditRules> {
    const { sources: all, machinePolicy } = await resolveSettings({ cwd: places.folder });
    const managed = all.filter(({ source }) => source === "managed");
    const isManagedOnly = managed.some(({ settings }) => settings.allowManagedPermissionRulesOnly);
    const sources = isManagedOnly ? managed : all;
    const settled = await Promise.all(all.map(maySettle));
    const trusted = all.filter((_, at) => settled[at]);

    const added = trusted.flatMap(({ settings }) =>
      (settings.permissions?.additionalDirectories ?? []).map((given) =>
        given.startsWith("~/") ? join(homedir(), given.slice(2)) : resolve(places.folder, given),
      ),
    );

    return new EditRules({
      sources,
      trusted: sources.filter((source) => trusted.includes(source)),
      places,
      folders: [...new Set([places.cwd, places.folder, ...added])],
      isPartial: Boolean(machinePolicy?.didNotLoad),
      loaded: isManagedOnly ? undefined : all.flatMap(({ path }) => path ?? []),
    });
  }

  get blocksOutside(): boolean {
    return this.sources.some(
      ({ settings }) => settings.permissions?.blockWritesOutsideWorkingDirectories,
    );
  }

  denies(edited: Edited): boolean {
    return this.restricts("deny", ["Edit", "Read"], edited);
  }

  readDenials(): Test | undefined {
    return this.denials(["Read"]);
  }

  denials(tools: string[]): Test | undefined {
    const tests = this.sources.flatMap((source) =>
      tools.flatMap((wanted): Test[] => {
        const rules = rulesOf(source, "deny").filter(({ tool }) => tool === wanted);

        if (rules.some(({ pattern }) => EVERYTHING.has(pattern))) {
          return [() => true];
        }

        return rules.length > 0 ? [coveredBy(rules, this.from(source, "deny"))] : [];
      }),
    );

    return tests.length > 0 ? (path) => tests.some((denies) => denies(path)) : undefined;
  }

  deniesNew(): boolean {
    return this.sources.some((source) =>
      rulesOf(source, "deny").some(
        ({ tool, pattern }) => tool === "Write" && EVERYTHING.has(pattern),
      ),
    );
  }

  asks(edited: Edited): boolean {
    return this.restricts("ask", ["Edit"], edited);
  }

  allows({ paths }: Edited): boolean {
    return paths.every((path) =>
      this.trusted.some((source) => {
        const rules = rulesOf(source, "allow").filter(({ tool }) => tool === "Edit");
        const from: From = { ...this.from(source, "allow"), folders: [this.places.cwd] };
        const isEverywhere = rules.some(({ pattern }) => pattern === undefined);
        const isAnywhereInside = rules.some(({ pattern }) => pattern === "*" || pattern === "**");

        return (
          isEverywhere ||
          (isAnywhereInside && isInside(this.folders, path)) ||
          coveredBy(rules, from)(path)
        );
      }),
    );
  }

  private restricts(kind: Kind, tools: string[], { paths, creates }: Edited): boolean {
    return this.sources.some((source) => {
      const rules = rulesOf(source, kind);
      const from = this.from(source, kind);

      const isWhole = ({ tool, pattern }: Rule) =>
        EVERYTHING.has(pattern) && (tools.includes(tool) || (creates && tool === "Write"));

      return (
        rules.some(isWhole) ||
        tools.some((wanted) => {
          const own = rules.filter(({ tool }) => tool === wanted);

          return paths.some(coveredBy(own, from));
        })
      );
    });
  }

  private from(source: Source, kind: Kind): From {
    return { source, folder: this.places.folder, folders: this.folders, kind };
  }
}
