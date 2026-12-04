import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Scene } from "../../Core/tools/snapshot";
import { DEMO_DIR, buildDemoRepo } from "./demo-repo";

let demo: Promise<string> | undefined;
const demoRepo = () => {
  demo ??= buildDemoRepo();
  return demo;
};

const RED_DOT =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const GREY_DOT =
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
const SVG_BEFORE =
  '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><circle cx="60" cy="60" r="50" fill="#7c5cff"/></svg>\n';
const SVG_AFTER =
  '<svg xmlns="http://www.w3.org/2000/svg" width="120" height="120"><rect x="10" y="10" width="100" height="100" rx="24" fill="#ff7a45"/></svg>\n';

function imageRepo(scratch: string): string {
  const repo = join(scratch, "images");
  mkdirSync(repo, { recursive: true });
  let tick = 0;
  const git = (...args: string[]) => {
    const stamp = `${1_767_225_600 + tick++ * 3_600} +0000`;
    const run = Bun.spawnSync(["git", ...args], {
      cwd: repo,
      env: {
        ...process.env,
        GIT_CONFIG_NOSYSTEM: "1",
        GIT_CONFIG_GLOBAL: join(scratch, "empty.gitconfig"),
        GIT_AUTHOR_NAME: "Test Author",
        GIT_AUTHOR_EMAIL: "author@example.invalid",
        GIT_COMMITTER_NAME: "Test Author",
        GIT_COMMITTER_EMAIL: "author@example.invalid",
        GIT_AUTHOR_DATE: stamp,
        GIT_COMMITTER_DATE: stamp,
      },
      stdout: "ignore",
      stderr: "pipe",
    });
    if (run.exitCode !== 0) throw new Error(`git ${args.join(" ")}: ${run.stderr.toString()}`);
  };
  writeFileSync(join(scratch, "empty.gitconfig"), "");
  git("init", "-q", "-b", "main");
  writeFileSync(join(repo, "logo.svg"), SVG_BEFORE);
  writeFileSync(join(repo, "dot.png"), Buffer.from(RED_DOT, "base64"));
  git("add", "-A");
  git("commit", "-q", "-m", "Add images");
  git("tag", "v1");
  writeFileSync(join(repo, "logo.svg"), SVG_AFTER);
  writeFileSync(join(repo, "dot.png"), Buffer.from(GREY_DOT, "base64"));
  git("add", "-A");
  git("commit", "-q", "-m", "Change images");
  return repo;
}

const env = (scratch: string) => ({ NOBS_GIT_STATE_DIR: join(scratch, "state") });
const onDemo = (name: string, extra: string[] = []): Scene => ({
  name,
  args: [],
  env,
  prepare: async () => [await demoRepo(), ...extra],
});
const onImages = (name: string, file: string): Scene => ({
  name,
  args: [],
  env,
  prepare: (scratch) => [imageRepo(scratch), "--compare", "v1", "refs/heads/main", "--select", file],
});

export const scenes: Scene[] = [
  { name: "start", args: [], env },
  onDemo("log"),
  onDemo("compare", ["--compare", "refs/heads/main", "refs/heads/feature/greetings"]),
  onDemo("changes", ["--mode", "changes"]),
  onDemo("picker", ["--popup", "picker"]),
  onDemo("switcher", ["--popup", "repos"]),
  onDemo("flow", ["--popup", "flow"]),
  {
    name: "repositories",
    args: [],
    env,
    prepare: async () => {
      await demoRepo();
      return [DEMO_DIR];
    },
  },
  onImages("image-svg", "logo.svg"),
  onImages("image-png", "dot.png"),
];
