import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

export const DEMO_DIR = join(tmpdir(), "nobs-git-demo");
const DEMO_EPOCH = 1_767_225_600;
const DEMO_STEP = 3_600;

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
  let tick = 0;
  const git = async (...args: string[]): Promise<string> => {
    const stamp = `${DEMO_EPOCH + tick * DEMO_STEP} +0000`;
    if (args.some((a) => a === "commit" || a === "cherry-pick")) tick++;
    const proc = Bun.spawn(["git", ...args], {
      cwd: repo,
      env: { ...env, GIT_AUTHOR_DATE: stamp, GIT_COMMITTER_DATE: stamp },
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

  const origin = join(DEMO_DIR, "origin.git");
  await git("init", "-q", "--bare", "-b", "main", origin);
  await git("remote", "add", "origin", origin);
  await git("push", "-q", "-u", "origin", "main", "feature/greetings", "release");

  await git("branch", "topic/merged-gone", "main~1");
  await git("push", "-q", "-u", "origin", "topic/merged-gone");
  await git("switch", "-q", "-c", "topic/unmerged-gone", "main");
  write("spike.txt", "spike\n");
  await commit("Spike that was never merged");
  await git("push", "-q", "-u", "origin", "topic/unmerged-gone");
  await git("switch", "-q", "main");
  await git("push", "-q", "origin", "--delete", "topic/merged-gone", "topic/unmerged-gone");

  await git("switch", "-q", "-c", "elsewhere", "main");
  write("upstream.txt", "pushed from another clone\n");
  await commit("Work pushed from another clone");
  await git("push", "-q", "origin", "elsewhere:main");
  await git("switch", "-q", "main");
  await git("branch", "-q", "-D", "elsewhere");
  await git("fetch", "-q", "--prune", "origin");

  await git("branch", "develop", "main");
  await git("switch", "-q", "-c", "epic/search", "develop");
  write("search.txt", "search epic\n");
  await commit("Start the search epic");
  await git("switch", "-q", "-c", "epic/versioning", "develop");
  write("version.txt", "2.0.0-epic\n");
  await commit("Versioning epic bumps the version");
  await git("switch", "-q", "release");
  write("version.txt", "1.1.1\n");
  await commit("Release 1.1.1 hotfix");
  await git("switch", "-q", "main");
  write(
    ".branchflow.yml",
    [
      "branches:",
      "  release:",
      "    into: [main]",
      "  main:",
      "    into: [develop]",
      "  develop:",
      "    into: ['epic/*']",
      "  'epic/*':",
      "    can_merge_into: [release, 'epic/*']",
      "",
    ].join("\n"),
  );
  await commit("Add the branch flow");

  write("local.txt", "not pushed yet\n");
  await commit("Local work not pushed yet");
  write("greeting.txt", "hello from main, edited\n");
  write("notes.txt", "scratch\n");
  write("config.json", '{"mode": "main", "verbose": true}\n');
  await git("add", "config.json");
  rmSync(join(repo, "src", "lib.txt"));
  await git("mv", "later.txt", "later-notes.txt");

  const second = join(DEMO_DIR, "website");
  mkdirSync(second);
  writeFileSync(join(second, "index.html"), "<h1>hi</h1>\n");
  await git("-C", second, "init", "-q", "-b", "main");
  await git("-C", second, "add", "-A");
  await git("-C", second, "commit", "-q", "-m", "First page");
  seedRecent([repo, second, join(DEMO_DIR, "archived-tool")]);
  return repo;
}

export const STATE_DIR = join(DEMO_DIR, "state");

function seedRecent(paths: string[]) {
  mkdirSync(STATE_DIR, { recursive: true });
  const now = Math.floor(Date.now() / 1000);
  const list = paths.map((path, i) => ({ path, opened: now - i * 7200 }));
  writeFileSync(join(STATE_DIR, "recent.json"), JSON.stringify(list, null, 2));
}
