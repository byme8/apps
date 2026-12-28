import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, parse } from "node:path";

import { isObject } from "../../calls";
import { log, logError } from "../../log";
import { RequestError, type ScenarioInfo } from "../../protocol";
import { type Grouped, scenarios as builtIn } from "./scenarios";
import type { Act } from "./script/act";
import { readAct } from "./script/read";

const NAME = /^[a-z0-9-]+$/i;
const KIND = ".json";

function scenarioFrom(name: string, source: string): Grouped {
  const saved: unknown = JSON.parse(source);

  if (!isObject(saved) || typeof saved.about !== "string" || !Array.isArray(saved.acts)) {
    throw new RequestError("badRequest", "The file is not a saved scenario.");
  }

  const acts = saved.acts.map(readAct);

  return { name, about: saved.about, group: "saved", steps: [{ do: "acts", acts }] };
}

export class Library {
  private saved: Grouped[] = [];

  constructor(private readonly folder: string | undefined) {
    this.read();
  }

  all(): Grouped[] {
    return [...builtIn, ...this.saved];
  }

  list(): ScenarioInfo[] {
    return this.all().map(({ name, about, group }) => ({ name, about, group }));
  }

  find(wanted: string | undefined): Grouped | undefined {
    return this.all().find(({ name }) => name.toLowerCase() === wanted?.toLowerCase());
  }

  save(name: string, about: string, acts: readonly Act[]): void {
    if (!NAME.test(name)) {
      throw new RequestError("badRequest", "Use letters, digits and dashes only.");
    }

    if (this.find(name)) {
      throw new RequestError("badRequest", "A scenario with this name already exists.");
    }

    if (acts.length === 0 || this.folder === undefined) {
      throw new RequestError("badRequest", "Nothing was done by hand since the last message.");
    }

    mkdirSync(this.folder, { recursive: true });

    const content = `${JSON.stringify({ about, acts }, null, 2)}\n`;

    writeFileSync(join(this.folder, `${name}${KIND}`), content, { flag: "wx" });
    this.read();
  }

  private read(): void {
    this.saved = this.files().flatMap((file) => this.readFile(file));
  }

  private files(): string[] {
    if (this.folder === undefined) {
      return [];
    }

    try {
      return readdirSync(this.folder)
        .filter((file) => parse(file).ext === KIND)
        .sort();
    } catch {
      return [];
    }
  }

  private readFile(file: string): Grouped[] {
    try {
      const source = readFileSync(join(this.folder ?? "", file), "utf8");

      return [scenarioFrom(parse(file).name, source)];
    } catch (error) {
      logError("a saved scenario", error);
      log(`${file} is left out.`);

      return [];
    }
  }
}
