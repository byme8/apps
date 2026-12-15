import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../Core/tools/snapshot";

const RATE = 16_000;
const SECONDS = 4;
const PROJECT = "project";
const TAKE = "take.wav";

function wav(): Buffer {
  const frames = RATE * SECONDS;
  const data = Buffer.alloc(frames * 2);
  for (let i = 0; i < frames; i++) {
    const t = i / RATE;
    const envelope = Math.abs(Math.sin(Math.PI * t * 1.5)) * (0.3 + 0.6 * (t / SECONDS));
    const sample = envelope * (0.7 * Math.sin(2 * Math.PI * 220 * t) + 0.3 * Math.sin(2 * Math.PI * 330 * t));
    data.writeInt16LE(Math.round(sample * 32_000), i * 2);
  }
  const header = Buffer.alloc(44);
  header.write("RIFF", 0, "ascii");
  header.writeUInt32LE(36 + data.length, 4);
  header.write("WAVE", 8, "ascii");
  header.write("fmt ", 12, "ascii");
  header.writeUInt32LE(16, 16);
  header.writeUInt16LE(1, 20);
  header.writeUInt16LE(1, 22);
  header.writeUInt32LE(RATE, 24);
  header.writeUInt32LE(RATE * 2, 28);
  header.writeUInt16LE(2, 32);
  header.writeUInt16LE(16, 34);
  header.write("data", 36, "ascii");
  header.writeUInt32LE(data.length, 40);
  return Buffer.concat([header, data]);
}

type Mod = { kind: "cut" | "trim"; start: number; end: number };

function project(scratch: string, mods: Mod[]): string[] {
  const dir = join(scratch, PROJECT);
  mkdirSync(dir, { recursive: true });
  writeFileSync(join(dir, TAKE), wav());
  const track = {
    id: 1,
    name: "Take 1",
    group: "Recordings",
    source: TAKE,
    rate: RATE,
    frames: RATE * SECONDS,
    offset: 0,
    mods,
  };
  const file = { version: 2, name: "Fixture", groups: ["Recordings"], tracks: [track], next_id: 2 };
  writeFileSync(join(dir, "project.json"), JSON.stringify(file, null, 2));
  return [PROJECT];
}

const env = () => ({ NOBS_FIXTURE: "1" });

export const scenes: Scene[] = [
  { name: "empty", args: [], env },
  { name: "track", args: [], env, prepare: (scratch) => project(scratch, []) },
  {
    name: "modifications",
    args: [],
    env,
    prepare: (scratch) =>
      project(scratch, [
        { kind: "trim", start: RATE / 4, end: RATE * 3.5 },
        { kind: "cut", start: RATE, end: RATE * 1.5 },
      ]),
  },
];
