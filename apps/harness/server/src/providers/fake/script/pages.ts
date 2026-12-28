import { readdirSync, rmSync } from "node:fs";
import { rm, rmdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const FOLDER = join(tmpdir(), "harness-by-hand");
const PROCESS = /^[1-9][0-9]*$/;

function isRunning(id: number): boolean {
  try {
    return process.kill(id, 0);
  } catch (error) {
    return error instanceof Error && "code" in error && error.code === "EPERM";
  }
}

function folders(): string[] {
  try {
    return readdirSync(FOLDER);
  } catch {
    return [];
  }
}

export function removePagesOfDead(): void {
  const left = folders().filter((name) => PROCESS.test(name) && !isRunning(Number(name)));

  for (const name of left) {
    rmSync(join(FOLDER, name), { recursive: true, force: true });
  }
}

export class HandPages {
  private readonly ofProcess = join(FOLDER, String(process.pid));
  private readonly folder: string;

  constructor(session: string) {
    this.folder = join(this.ofProcess, session);
  }

  pathOf(file: string): string {
    return join(this.folder, `${file}.html`);
  }

  async remove(): Promise<void> {
    await rm(this.folder, { recursive: true, force: true });
    await rmdir(this.ofProcess).catch(() => undefined);
  }
}
