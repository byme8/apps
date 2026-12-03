import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

export const DEMO_DIR = join(tmpdir(), "nobs-git-demo");

export async function buildDemoRepo(): Promise<string> {
  rmSync(DEMO_DIR, { recursive: true, force: true });
  mkdirSync(DEMO_DIR, { recursive: true });
  const config = join(DEMO_DIR, "empty.gitconfig");
  writeFileSync(config, "");
  const repo = join(DEMO_DIR, "repo");
  mkdirSync(repo);
  const env = {
    ...process.env,
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: config,
    GIT_AUTHOR_NAME: "Test Author",
    GIT_AUTHOR_EMAIL: "author@example.invalid",
    GIT_COMMITTER_NAME: "Test Author",
    GIT_COMMITTER_EMAIL: "author@example.invalid",
  };
  const git = async (...args: string[]): Promise<string> => {
    const proc = Bun.spawn(["git", ...args], {
      cwd: repo,
      env,
      windowsHide: true,
      stdout: "pipe",
      stderr: "pipe",
    });
    const [out, err, code] = await Promise.all([
      new Response(proc.stdout).text(),
      new Response(proc.stderr).text(),
      proc.exited,
    ]);
    if (code !== 0) throw new Error(`git ${args.join(" ")} failed (${code}): ${out} ${err}`);
    return out.trim();
  };
  const write = (file: string, text: string) => {
    const path = join(repo, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  };
  const commit = async (subject: string) => {
    await git("add", "-A");
    await git("commit", "-q", "-m", subject);
  };

  await git("init", "-q", "-b", "main");
  write("greeting.txt", "hello\n");
  write("config.json", '{"mode": "base"}\n');
  write("README.md", "Readme with a tpyo\n");
  write("old.txt", "to be removed\n");
  write("src/lib.txt", "library\n");
  await commit("Initial commit");

  await git("switch", "-q", "-c", "feature/greetings");
  write("greeting.txt", "hello from the feature\n");
  write("config.json", '{"mode": "feature"}\n');
  await commit("Greet from the feature");
  write("README.md", "Readme with a typo\n");
  await commit("Fix typo in README");
  const picked = await git("rev-parse", "HEAD");
  write("docs/new_feature.txt", "new\n");
  await git("rm", "-q", "old.txt");
  await commit("Add new feature and drop old file");

  await git("switch", "-q", "main");
  write("greeting.txt", "hello from main\n");
  write("config.json", '{"mode": "main"}\n');
  await commit("Greet from main");
  write("main_only.txt", "main\n");
  await commit("Add a main-only file");
  await git("cherry-pick", picked);
  await git("branch", "release");
  await git("tag", "v1.1.0");
  write("later.txt", "later\n");
  await commit("Work after the release");
  return repo;
}
