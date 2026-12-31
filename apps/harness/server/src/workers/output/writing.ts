import { closeSync, ftruncateSync, openSync, readSync, writeFileSync, writeSync } from "node:fs";
import { join } from "node:path";

const KEPT_BYTES = 5_000_000;
const HELD_CHARACTERS = 50_000_000;
const CONTINUES = 0x80;
const CONTINUES_MASK = 0xc0;

export interface Cut {
  start: number;
  left: number;
}

export const logOf = (folder: string, command: number) => join(folder, `${command}.log`);
export const cutOf = (folder: string, command: number) => join(folder, `${command}.cut.json`);

const isInside = (byte: number | undefined) =>
  byte !== undefined && (byte & CONTINUES_MASK) === CONTINUES;

export class OutputFile {
  private readonly file: number;
  private bytes = 0;
  private characters = 0;
  private start: { bytes: number; characters: number } | undefined;

  constructor(
    private readonly folder: string,
    private readonly command: number,
  ) {
    this.file = openSync(logOf(folder, command), "w+", 0o600);
  }

  write(part: string): void {
    const bytes = Buffer.from(part);

    writeSync(this.file, bytes, 0, bytes.length, this.bytes);
    this.bytes += bytes.length;
    this.characters += part.length;

    if (this.bytes > KEPT_BYTES * 2) {
      this.cut();
    }
  }

  close(): void {
    if (this.bytes > KEPT_BYTES) {
      this.cut();
    }

    closeSync(this.file);
  }

  private cut(): void {
    const half = KEPT_BYTES / 2;

    this.start ??= this.beginning(half);

    const end = this.read(this.bytes - half, half);
    const kept = end.subarray(end.findIndex((byte) => !isInside(byte)));
    const { bytes, characters } = this.start;

    writeSync(this.file, kept, 0, kept.length, bytes);
    ftruncateSync(this.file, bytes + kept.length);
    this.bytes = bytes + kept.length;

    const left = this.characters - characters - kept.toString("utf8").length;
    const cut: Cut = { start: characters, left };

    writeFileSync(cutOf(this.folder, this.command), JSON.stringify(cut), { mode: 0o600 });
  }

  private beginning(most: number): { bytes: number; characters: number } {
    const text = this.read(0, most + 1);
    let bytes = most;

    while (isInside(text[bytes])) {
      bytes -= 1;
    }

    return { bytes, characters: text.subarray(0, bytes).toString("utf8").length };
  }

  private read(from: number, length: number): Buffer {
    const into = Buffer.alloc(length);

    return into.subarray(0, readSync(this.file, into, 0, length, from));
  }
}

export class Held {
  private start = "";
  private rest = "";
  private characters = 0;

  add(part: string): void {
    this.characters += part.length;
    this.rest += part;

    if (this.rest.length > HELD_CHARACTERS * 2) {
      this.cut();
    }
  }

  isCut(): boolean {
    return this.characters > HELD_CHARACTERS;
  }

  text(): string {
    if (!this.isCut()) {
      return this.rest;
    }

    this.cut();

    const left = this.characters - this.start.length - this.rest.length;

    return `${this.start}\n[${left.toLocaleString("en-US")} characters left out]\n${this.rest}`;
  }

  private cut(): void {
    const half = HELD_CHARACTERS / 2;

    if (!this.start) {
      this.start = this.rest.slice(0, half);
      this.rest = this.rest.slice(half);
    }

    this.rest = this.rest.slice(-half);
  }
}
