import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Scene } from "../../Core/tools/snapshot";

const ROOT = "Projects";
const STAMP = new Date("2026-01-15T09:30:00Z");

const FILES: Record<string, number> = {
  "app/node_modules/react/index.js": 182_000,
  "app/node_modules/react/cjs/react.development.js": 2_640_000,
  "app/node_modules/lodash/lodash.js": 544_000,
  "app/node_modules/typescript/lib/typescript.js": 9_120_000,
  "app/src/main.ts": 12_400,
  "app/src/view.ts": 8_300,
  "app/package.json": 1_200,
  "app/dist/bundle.js": 1_480_000,
  "photos/2025/beach.jpg": 4_800_000,
  "photos/2025/city.jpg": 3_900_000,
  "photos/2024/forest.jpg": 5_200_000,
  "videos/trip.mov": 24_000_000,
  "notes/todo.md": 2_100,
  "notes/ideas.md": 3_400,
  "archive.zip": 7_500_000,
  "readme.txt": 900,
};

function buildTree(scratch: string): void {
  const root = join(scratch, ROOT);
  const dirs = new Set<string>([root]);
  for (const [relative, bytes] of Object.entries(FILES)) {
    const file = join(root, relative);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, Buffer.alloc(bytes, 0x61));
    utimesSync(file, STAMP, STAMP);
    for (let dir = dirname(file); dir.startsWith(root); dir = dirname(dir)) dirs.add(dir);
  }
  for (const dir of [...dirs].sort((a, b) => b.length - a.length)) utimesSync(dir, STAMP, STAMP);
}

const env = () => ({ NOBS_FIXTURE: "1" });

const onTree = (name: string, extra: string[]): Scene => ({
  name,
  args: [],
  env,
  prepare: (scratch) => {
    buildTree(scratch);
    return [ROOT, ...extra];
  },
});

export const scenes: Scene[] = [
  onTree("columns", []),
  onTree("columns-selected", ["--select", "app/node_modules"]),
  { name: "quick-fixes", args: ["--quick-fixes"], env },
];
