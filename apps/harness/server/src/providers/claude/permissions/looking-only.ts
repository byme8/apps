import { readFile, readdir } from "node:fs/promises";
import { basename, dirname, join } from "node:path";

import { fieldsOf, text } from "../fields";
import { ownFolder } from "../../permissions/places";

const BUILT_IN = new Set(["Explore", "Plan"]);
const EDIT = /^Edit(?:\(\*{0,2}\))?$/u;
const HEAD = /^---\r?\n([\s\S]*?)\r?\n---/u;
const DENIED = /^disallowedTools:[ \t]*(.*(?:\r?\n[ \t]*-[ \t].*)*)/mu;
const NAME = /^name:[ \t]*["']?([^"'\r\n]*?)["']?[ \t]*$/mu;

type Definition = { name: string; deniesEdit: boolean };

function listed(value: string): string[] {
  return value.split(/[,\n]/u).map((part) =>
    part
      .trim()
      .replace(/^-[ \t]+/u, "")
      .replace(/^[["'\s]+|[\]"'\s]+$/gu, ""),
  );
}

function definitionIn(file: string, source: string): Definition {
  const head = HEAD.exec(source)?.[1] ?? "";
  const denied = listed(DENIED.exec(head)?.[1] ?? "");

  return {
    name: NAME.exec(head)?.[1] || basename(file, ".md"),
    deniesEdit: denied.some((tool) => EDIT.test(tool)),
  };
}

async function definitions(folder: string): Promise<Definition[]> {
  const names = await readdir(folder, { recursive: true }).catch(() => []);
  const files = names.filter((name) => name.endsWith(".md")).map((name) => join(folder, name));

  return Promise.all(files.map(async (file) => definitionIn(file, await readFile(file, "utf8"))));
}

function upwards(folder: string): string[] {
  const parent = dirname(folder);

  return parent === folder ? [folder] : [folder, ...upwards(parent)];
}

async function pluginFolders(plugin: string): Promise<string[]> {
  const file = join(ownFolder(), "plugins", "installed_plugins.json");
  const source = await readFile(file, "utf8").catch(() => "{}");
  const plugins = Object.entries(fieldsOf(fieldsOf(JSON.parse(source)).plugins));

  const installs = plugins.flatMap(([name, all]) =>
    name.startsWith(`${plugin}@`) && Array.isArray(all) ? all : [],
  );

  return installs.flatMap((install) => text(fieldsOf(install).installPath) ?? []);
}

async function foldersFor(agent: string, cwd: string): Promise<string[]> {
  const at = agent.indexOf(":");

  if (at >= 0) {
    return pluginFolders(agent.slice(0, at));
  }

  return [...upwards(cwd).map((folder) => join(folder, ".claude")), ownFolder()];
}

export async function onlyLooks(agent: string, cwd: string): Promise<boolean> {
  if (agent === "" || BUILT_IN.has(agent)) {
    return agent !== "";
  }

  const folders = await foldersFor(agent, cwd);
  const name = agent.slice(agent.lastIndexOf(":") + 1);
  const found = await Promise.all(folders.map((folder) => definitions(join(folder, "agents"))));

  return found.flat().find((one) => one.name === name)?.deniesEdit ?? false;
}
