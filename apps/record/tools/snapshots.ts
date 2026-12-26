import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../../tools/snapshot";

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

type Filter = { type: string; [parameter: string]: unknown };

type Flow =
  | { link: "voice"; filters: Filter[] }
  | { link: "file"; path: string; changes?: { filters: Filter[]; base: Filter[] } };

const FLOW_FILE = "Interview.yaml";

const interview = (ratio: number): Filter[] => [
  { type: "high_pass", frequency_hz: 80, slope_db_per_octave: 12 },
  { type: "compressor", threshold_db: -22, ratio, knee_db: 6, attack_ms: 10, release_ms: 120, makeup_db: 0 },
  { type: "limiter", ceiling_dbtp: -1, release_ms: 50 },
];

const LINKED: Flow = { link: "file", path: FLOW_FILE };
const LINKED_CHANGED: Flow = { ...LINKED, changes: { filters: interview(4), base: interview(3) } };

function flowFile(scratch: string, ratio: number) {
  const file = { version: 1, name: "Interview", filters: interview(ratio) };
  writeFileSync(join(scratch, PROJECT, FLOW_FILE), JSON.stringify(file, null, 2));
}

const VOICE: Flow = {
  link: "voice",
  filters: [
    { type: "high_pass", frequency_hz: 80, slope_db_per_octave: 12 },
    { type: "denoise", max_reduction_db: 12 },
    { type: "loudness", target_lufs: -20, max_gain_db: 30 },
    { type: "leveler", target_lufs: -20, range_db: 15 },
    {
      type: "eq",
      bands: [
        { shape: "peak", frequency_hz: 250, gain_db: -3, q: 1 },
        { shape: "high_shelf", frequency_hz: 4000, gain_db: 2, q: 0.7 },
      ],
    },
    { type: "de_esser", from_hz: 5000, to_hz: 9000, threshold_db: -30, max_reduction_db: 6 },
    {
      type: "compressor",
      threshold_db: -22,
      ratio: 3,
      knee_db: 6,
      attack_ms: 10,
      release_ms: 120,
      makeup_db: 0,
    },
    { type: "loudness", target_lufs: -16, max_gain_db: 12 },
    { type: "limiter", ceiling_dbtp: -1, release_ms: 50 },
  ],
};

const OLDER_VOICE: Flow = {
  link: "voice",
  filters: [
    { type: "high_pass", frequency_hz: 80, slope_db_per_octave: 12 },
    { type: "loudness", target_lufs: -16, max_gain_db: 30 },
    { type: "limiter", ceiling_dbtp: -1, release_ms: 50 },
  ],
};

function project(scratch: string, mods: Mod[], flow?: Flow): string[] {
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
    flow,
  };
  const file = { version: 3, name: "Fixture", groups: ["Recordings"], tracks: [track], next_id: 2 };
  writeFileSync(join(dir, "project.json"), JSON.stringify(file, null, 2));
  return [PROJECT];
}

const env = () => ({ A_FIXTURE: "1" });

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
  {
    name: "filters",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 9"' }),
    prepare: (scratch) => project(scratch, [], VOICE),
  },
  {
    name: "cards",
    args: [],
    env: () => ({
      ...env(),
      UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 9"\x1fpress quiet button "Compressor"',
    }),
    prepare: (scratch) => project(scratch, [], VOICE),
  },
  {
    name: "cards-changed",
    args: [],
    env: () => ({
      ...env(),
      UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 9"\x1fpress filter switch "Noise reduction"',
    }),
    prepare: (scratch) => project(scratch, [], VOICE),
  },
  {
    name: "file-linked",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 3"' }),
    prepare: (scratch) => {
      const args = project(scratch, [], LINKED_CHANGED);
      flowFile(scratch, 3);
      return args;
    },
  },
  {
    name: "file-missing",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 0"' }),
    prepare: (scratch) => project(scratch, [], LINKED),
  },
  {
    name: "file-invalid",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 0"' }),
    prepare: (scratch) => {
      const args = project(scratch, [], LINKED);
      flowFile(scratch, 50);
      return args;
    },
  },
  {
    name: "file-overwrite",
    args: [],
    env: () => ({
      ...env(),
      UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 3"\x1fpress button "Save..."\x1fkey home\x1fkey enter',
    }),
    prepare: (scratch) => {
      const args = project(scratch, [], LINKED_CHANGED);
      flowFile(scratch, 5);
      return args;
    },
  },
  {
    name: "update",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press segment "Filters 3"' }),
    prepare: (scratch) => project(scratch, [], OLDER_VOICE),
  },
  {
    name: "original",
    args: [],
    env: () => ({ ...env(), UI_KIT_SNAPSHOT_STEPS: 'press icon button "U+E802"' }),
    prepare: (scratch) => project(scratch, [], VOICE),
  },
];
