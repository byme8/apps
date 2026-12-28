import { existsSync, readFileSync, readdirSync } from "node:fs";
import { dirname, join } from "node:path";

const RULE = "=".repeat(80);
const LICENSE_FILE = /^(licen[sc]e|copying|notice)([.-]|$)/i;

type Manifest = {
  name: string;
  version: string;
  license?: string;
  author?: string | { name?: string };
  repository?: string | { url?: string };
  dependencies?: Record<string, string>;
  optionalDependencies?: Record<string, string>;
  peerDependencies?: Record<string, string>;
};

type Package = { folder: string; manifest: Manifest };

function manifestOf(folder: string): Manifest {
  return JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
}

function find(name: string, from: string): string | undefined {
  for (let folder = from; ; folder = dirname(folder)) {
    const found = join(folder, "node_modules", name);
    if (existsSync(join(found, "package.json"))) return found;
    if (folder === dirname(folder)) return undefined;
  }
}

export function productionPackages(root: string): Package[] {
  const found = new Map<string, Package>();
  const walk = (folder: string, manifest: Manifest) => {
    const { dependencies = {}, optionalDependencies, peerDependencies } = manifest;
    for (const name of Object.keys({ ...optionalDependencies, ...peerDependencies, ...dependencies })) {
      const at = find(name, folder);
      if (at === undefined && name in dependencies && !(name in (optionalDependencies ?? {}))) {
        throw new Error(`${name}, which ${manifest.name} needs, is not installed below ${root}`);
      }
      if (at === undefined || found.has(at)) continue;
      const own = manifestOf(at);
      found.set(at, { folder: at, manifest: own });
      walk(at, own);
    }
  };
  walk(root, manifestOf(root));
  return [...found.values()];
}

function repositoryOf({ repository }: Manifest): string {
  const url = typeof repository === "string" ? repository : repository?.url;
  return url === undefined ? "" : `  ${url.replace(/^git\+/, "").replace(/\.git$/, "")}`;
}

function textOf({ folder, manifest }: Package, withoutText: string[]): string {
  const files = readdirSync(folder).filter((file) => LICENSE_FILE.test(file)).sort();
  if (files.length > 0) return files.map((file) => readFileSync(join(folder, file), "utf8").trim()).join("\n\n");
  const { name, version, license, author } = manifest;
  if (!withoutText.includes(name) || license === undefined) {
    throw new Error(`${name} ${version} has no license file; look at its license and list it in notices.withoutText`);
  }
  const by = typeof author === "string" ? author : author?.name;
  return `The package holds no license text. It names the license ${license}${by === undefined ? "" : ` and the author ${by}`}.`;
}

export function npmLicenses(roots: string[], withoutText: string[]): string[] {
  const users = new Map<string, Set<string>>();
  for (const found of roots.flatMap(productionPackages)) {
    const { manifest } = found;
    const text = textOf(found, withoutText);
    const line = `  ${manifest.name} ${manifest.version} (${manifest.license ?? "see below"})${repositoryOf(manifest)}`;
    users.set(text, (users.get(text) ?? new Set()).add(line));
  }
  const parts = [...users].map(([text, lines]) => ({ text, lines: [...lines].sort() }));
  parts.sort((a, b) => (a.lines[0] < b.lines[0] ? -1 : 1));
  return parts.map(({ text, lines }) => [RULE, "npm packages, used by the program or its agent server:", ...lines, "", text, ""].join("\n"));
}
