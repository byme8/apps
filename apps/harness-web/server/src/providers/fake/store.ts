import { randomUUID } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";

import { isObject } from "../../calls";
import { logError } from "../../log";

const KIND = ".jsonl";
const SAFE_ID = /^[a-z0-9-]+$/i;

export type Line = { uuid: string; said?: string; context?: string };

export function newSessionId(): string {
  return `fake-${randomUUID()}`;
}

function lineFrom(line: string): Line[] {
  try {
    const value: unknown = JSON.parse(line);

    return isObject(value) && typeof value.uuid === "string" ? [value as Line] : [];
  } catch (error) {
    logError("a stored line", error);

    return [];
  }
}

export class Store {
  constructor(private readonly folder: string) {}

  has(id: string): boolean {
    return SAFE_ID.test(id) && existsSync(this.fileOf(id));
  }

  read(id: string): Line[] {
    const lines = readFileSync(this.fileOf(id), "utf8").split("\n");

    return lines.filter((line) => line.trim() !== "").flatMap(lineFrom);
  }

  append(id: string, line: Line): void {
    mkdirSync(this.folder, { recursive: true });
    appendFileSync(this.fileOf(id), `${JSON.stringify(line)}\n`);
  }

  remove(id: string): void {
    rmSync(this.fileOf(id), { force: true });
  }

  private fileOf(id: string): string {
    return join(this.folder, `${id}${KIND}`);
  }
}
