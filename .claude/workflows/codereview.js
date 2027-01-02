export const meta = {
  name: "codereview",
  description: "Read-only review of a change: bugs per shard, project rules over the whole, each finding checked by a skeptic",
  whenToUse:
    'Only when the user asks for a review, or after the user said "keep" to a shown feature. Never before, and once per change. It reads code only: no build, no test, no app, no fixes. With no args it reviews the uncommitted work against HEAD. {ref: "staged"} takes the staged files, {ref: "master...pins"} the commits of a branch. {folder: "/abs/worktrees/pins"} reviews another worktree. {paths: ["apps/harness/"]} limits it to paths, needed when several lines of work share one tree. {quick: true} looks for bugs only. {deep: true} allows up to 8 shards instead of 3.',
  phases: [
    { title: "Discover", detail: "list the changed files with git" },
    { title: "Review", detail: "bugs per shard, project rules and reuse over the whole change" },
    { title: "Verify", detail: "one skeptic per review tries to refute its findings" },
  ],
};

const input = typeof args === "string" && args.trim().startsWith("{") ? JSON.parse(args) : args;
const options = input && typeof input === "object" ? input : {};
const ref = options.ref || "HEAD";
const folder = options.folder || "";
const paths = [options.paths || []].flat();
const isQuick = Boolean(options.quick);
const MOST_SHARDS = options.deep ? 8 : 3;
const SHARD_LINES = 900;
const SHARD_FILES = 25;
const KINDS = ["rust", "server", "web", "android", "tools"];
const TIERS = ["Critical", "High", "Medium", "Low"];

const isRange = ref.includes("..");
const rightSide = isRange ? ref.split(/\.{2,3}/)[1] || "HEAD" : "HEAD";
const diffArgs = ref === "staged" ? "--cached" : ref;

const READ_ONLY = `This is a read-only review. Change no file. Read with Read, Grep, Glob and with git diff, git show, git log, rg, ls and cat in Bash. Start nothing else: no cargo, no bun, no tests, no build-check, no formatter, no app, no browser, no background process, no sub-agent. A claim is settled by reading the code, never by reproducing it. What only a run could decide, say so in the finding and go on.`;

const IN_BATCHES = `Read in large parallel batches: first the diff of your files, then each file whole, then the callers and the other side of each call that you need. Do not read a file twice.`;

const SCOPE = `Report what this change adds, breaks or makes worse. A bug that was there before counts only when it is Critical or High and stands in a file you read anyway; set isOld for it. Do not report: what a spec under specs/ decides, a preference of style, a missing test, a case that no user can reach, or what build-check already fails on (more than 256 lines in a file, too many files in a folder, formatting, clippy, licences). No findings is a good result; do not invent any.`;

const SEVERITY = `Tiers, by what happens to the user:
- Critical: data is lost or damaged, a secret leaks, a hostile page or another process gets control.
- High: a user meets it in ordinary use: a crash, a hang, a wrong result, an action that does nothing.
- Medium: it needs an unusual but realistic sequence, or it breaks a written rule of the project.
- Low: it costs the next developer time and nobody else.`;

const LAYOUT = `The repository is a Cargo workspace of desktop apps. apps/<name>/src is an app in Rust on gpui; crates/ui-kit-gpui is the shared UI kit. apps/harness is different: a Rust core (src/) in a Tauri window, a React UI (web/src/) and a TypeScript server (server/src/) that drives coding agents. packages/ui-kit-web is its web kit. Its phone app, where there is one, is in Kotlin.`;

const BUGS = {
  rust: `Rust:
- logic: wrong condition, boundary, order or field; a state that can be reached and is not handled; a name that no longer says what the code does
- panics in production code: unwrap, expect, indexing, slicing text at a byte that is not a char boundary, arithmetic that can overflow
- lost failures: an ignored Result, a save or send that fails and the user is not told
- concurrency: a lock held across a call back or a slow operation, answers that arrive in another order than they were asked, a stop or close in the middle of the work
- gpui: a Task that is dropped and so cancelled, a subscription that is not kept, an entity updated while it is being updated, a change without cx.notify, slow work on the UI thread
- files and processes: a child that outlives its owner, a partly written file, a path that works on only one of macOS and Windows
- unsafe code whose stated reason does not hold`,
  server: `TypeScript server of Harness (apps/harness/server):
- a promise nobody awaits or catches, a listener, timer or child process that stays after its session ended
- a turn that never ends for the app: an error, an abort or a closed session that is not told to the Rust side
- a message of the protocol whose shape differs from what src/server/ in Rust reads or writes; a call that is missing on one side
- a case that only one provider sends, handled as if all did`,
  tools: `Dev tools in TypeScript, run with bun (tools/, apps/*/tools):
- a command that fails while the tool reports success, or an exit code that is lost
- a process, temp folder or lock that stays behind after an error or Ctrl+C
- a tool that stops, overwrites or deletes something it did not make: the user's running app, their data, another worktree
- a path or command that works on only one of macOS and Windows`,
  android: `Android app in Kotlin with Compose:
- a coroutine in a scope that outlives its screen or ends too early, a cancellation that is caught as an error, slow work on the main thread
- state lost on rotation or when the system ends the process; state read without remember, or an effect with the wrong key
- a connection that is not opened again after sleep or a change of network, or opened twice
- a message whose shape differs from what the Rust side reads or writes
- keys, pairing and permissions: a secret in a log, a backup or plain storage, an exported component, an unchecked peer
- an API that the lowest supported version does not have`,
  web: `React UI (apps/harness/web, packages/ui-kit-web):
- an effect with a missing or wrong dependency, without clean-up, or that writes what it reads; a value captured once and used after it changed
- state kept across threads, rows or pages because a key is missing, or lost because a key changes
- focus and keys: focus lost after something closes, Escape that closes the wrong thing, an element that the keyboard does not reach or that has no name
- an answer of the core that comes late and overwrites newer input
- a long list or a fast stream that makes every row render again`,
};

const RULES = `Written rules. First read CLAUDE.md at the root and CLAUDE.md of each app in the list below; they are the source, this is what to look at:
- RULE-comment-policy: a new comment or docstring, except SAFETY: on unsafe and directives a tool reads
- RULE-no-shell-scripts: a new shell script where the project has no such convention
- RULE-generated: a hand edit in web/src/link/types/ or packages/ui-kit-web/src/theme.css; types that do not match the Rust types of the change
- RULE-stored-versions: a stored type of Harness that changed without a higher version, without a reader for the older one, or without a test in src/store/tests/
- RULE-providers: an agent named outside server/src/providers/
- RULE-no-login: code that signs in to an agent or reads its credentials
- RULE-hostile-pages: something a page asks for that takes effect without takeAction
- RULE-own-data: a test, check or demo that can open ~/.apps/harness or the real HOME
- child processes: a process started outside the app's one entry point (Git: src/git/cmd.rs), so that a console window opens on Windows
- RULE-kit-first and RULE-ui-kit-boundary: a component built in an app that the kit has or another app could use; a colour, size or font written by hand instead of a token
- RULE-ui-doc-sync, RULE-ui-doc-values, RULE-ui-doc-decisions: for the gpui kit and apps, a visible change that docs/ui-ux.md describes and that the change did not update, or a value there that differs from the code. Not for the web components of Harness.
- RULE-specs of Start and Tasks: a changed behaviour that their spec still describes the old way
Name the rule in the finding. A broken rule is Medium unless it harms the user.`;

const REUSE = `Reuse and size:
- the same decision, calculation or mapping written a second time; search the repository for the first one, judge by behaviour and name every place
- a helper, component or type that exists already in the app, the kit or crates/app-base
- code, options or parameters that nothing uses after this change, and leftovers: debug output, a probe whose name starts with __
- a new abstraction with one user that makes the code longer
These are Low, or Medium when the copies can drift apart and give the user two different answers.`;

const TESTS = `Changed tests: one that passes whatever the code does, one that depends on time or order, one that was weakened so that it passes. Do not ask for more tests.`;

const FILES_SCHEMA = {
  type: "object",
  additionalProperties: false,
  required: ["root", "isCheckedOut", "count", "files"],
  properties: {
    root: { type: "string", description: "output of git rev-parse --show-toplevel" },
    isCheckedOut: { type: "boolean", description: "whether the two commits named in the prompt are the same" },
    count: { type: "integer", description: "number of changed files as counted by wc -l, not by you" },
    files: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["path", "lines"],
        properties: {
          path: { type: "string", description: "path from the root, the new one for a renamed file" },
          lines: { type: "integer", description: "added plus removed lines; 0 for a binary file" },
        },
      },
    },
  },
};

const FINDINGS_SCHEMA = {
  type: "object",
  additionalProperties: false,
  required: ["findings"],
  properties: {
    findings: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["tier", "file", "line", "issue", "scenario", "fix", "isOld"],
        properties: {
          tier: { type: "string", enum: TIERS },
          rule: { type: "string", description: "the RULE-... that is broken, if any" },
          file: { type: "string", description: "path from the root of the repository" },
          line: { type: "integer", description: "the line of the cause" },
          issue: { type: "string", description: "what is wrong and why, in one or two sentences" },
          scenario: { type: "string", description: "the steps or state that lead to it, and what then happens" },
          fix: { type: "string", description: "the smallest change that removes the cause" },
          isOld: { type: "boolean", description: "true when it was there before this change" },
        },
      },
    },
  },
};

const VERDICTS_SCHEMA = {
  type: "object",
  additionalProperties: false,
  required: ["verdicts"],
  properties: {
    verdicts: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["index", "isReal", "tier", "reason"],
        properties: {
          index: { type: "integer", description: "number of the finding in the prompt" },
          isReal: { type: "boolean" },
          tier: { type: "string", enum: TIERS, description: "your own tier, also when it is the same" },
          reason: { type: "string", description: "what you read that decides it, with file:line" },
        },
      },
    },
  },
};

function kindOf(path) {
  if (/(^|\/)(node_modules|target|dist|snapshots|specs|worktrees)\//.test(path)) return "skipped";
  if (/web\/src\/link\/types(\/|\.ts$)|ui-kit-web\/src\/theme\.css$/.test(path)) return "generated";
  if (/^(CLAUDE|README)\.md$|\/CLAUDE\.md$|^docs\/.*\.md$|Cargo\.toml$|package\.json$|clippy\.toml$/.test(path)) return "papers";
  if (!/\.(rs|ts|tsx|js|css|html|wgsl|hlsl|kts?)$|(^|\/)AndroidManifest\.xml$/.test(path)) return "skipped";
  if (/(^|\/)(tests?|androidTest|e2e|checks|scenes)\//.test(path) || /\.test\.tsx?$/.test(path)) return "tests";
  if (/\.(rs|wgsl|hlsl)$/.test(path)) return "rust";
  if (/\.(kts?|xml)$/.test(path)) return "android";
  return /^(apps\/harness\/web|packages)\//.test(path) ? "web" : /^apps\/harness\/server\//.test(path) ? "server" : "tools";
}

function sharded(files) {
  const total = files.reduce((sum, { lines }) => sum + lines, 0);
  const wanted = Math.max(Math.ceil(total / SHARD_LINES), Math.ceil(files.length / SHARD_FILES), 1);
  const count = Math.min(wanted, MOST_SHARDS, files.length);
  const shards = Array.from({ length: count }, () => []);
  let before = 0;

  for (const file of files) {
    const at = Math.min(Math.floor((before / Math.max(total, 1)) * count), count - 1);

    shards[at].push(file);
    before += file.lines;
  }

  if (wanted > count) {
    log(`${total} changed lines need ${wanted} shards, the limit is ${count}: each reviewer reads more. Pass {deep: true} or {paths: [...]}.`);
  }

  return shards.filter((shard) => shard.length > 0);
}

phase("Discover");

const where = folder ? `Work in ${folder}: start each command with cd to it.` : "Work in the current folder.";
const limit = paths.length > 0 ? ` -- ${paths.map((path) => `':(top)${path}'`).join(" ")}` : "";
const withNew = !isRange && ref !== "staged";

const found = await agent(
  `${where} List the changed files of a git repository; read no file and judge nothing. Run:
1. git rev-parse --show-toplevel
2. git rev-parse '${rightSide}^{commit}' HEAD   (isCheckedOut: are the two the same?)
3. git diff --numstat --diff-filter=d -M ${diffArgs}${limit}
${withNew ? `4. cd to the folder of step 1, then: git ls-files --others --exclude-standard${limit}   and wc -l for each of these new files\n` : ""}Count the lines of these lists with wc -l and return that as count. Return every file, none left out, also pictures and documents. For a renamed file give the new path in full.`,
  { label: "changed files", phase: "Discover", schema: FILES_SCHEMA, model: "haiku" },
);

if (!found) throw new Error("the changed files could not be listed");
if (!found.isCheckedOut) throw new Error(`${rightSide} is not checked out there; pass {folder} with the worktree that has it`);

const { root } = found;
const byKind = { rust: [], server: [], web: [], android: [], tools: [], tests: [], papers: [], generated: [], skipped: [] };

for (const file of [...found.files].sort((one, other) => (one.path < other.path ? -1 : 1))) {
  byKind[kindOf(file.path)].push(file);
}

const code = KINDS.flatMap((kind) => byKind[kind]);
const reviewed = [...code, ...byKind.tests, ...byKind.papers, ...byKind.generated];
const notRead = byKind.skipped.map(({ path }) => path);
const isComplete = found.files.length === found.count;

log(Object.entries(byKind).map(([kind, files]) => `${kind} ${files.length}`).join(", "));
if (notRead.length > 0) log(`Not read: ${notRead.slice(0, 15).join(", ")}${notRead.length > 15 ? ` and ${notRead.length - 15} more` : ""}`);
if (!isComplete) log(`git counts ${found.count} changed files, ${found.files.length} were listed: some may be missing from this review.`);

const nothing = { root, isComplete, counts: { Critical: 0, High: 0, Medium: 0, Low: 0 }, fix: [], optional: [], old: [], unchecked: [], refuted: [], failed: [], notRead };

if (reviewed.length === 0) {
  log("Nothing to review.");

  return nothing;
}

const listed = (files) => files.map(({ path, lines }) => `- ${path} (${lines})`).join("\n");
const diffOf = `The change is the output of \`git diff ${diffArgs} -- <file>\` in ${root}${withNew ? "; a file that git does not track yet is new as a whole" : ""}. Use absolute paths below ${root}: other worktrees hold other versions of the same files.`;

function briefed(task, files) {
  return [READ_ONLY, LAYOUT, diffOf, IN_BATCHES, SCOPE, SEVERITY, task, `Files, with the number of changed lines:\n${listed(files)}`].join("\n\n");
}

const units = (code.length > 0 ? sharded(code) : []).map((files, at, all) => {
  const kinds = KINDS.filter((kind) => files.some(({ path }) => kindOf(path) === kind));

  return {
    name: all.length > 1 ? `bugs ${at + 1}/${all.length}` : "bugs",
    model: "opus",
    prompt: briefed(`Find the bugs. Follow each changed path from where it starts to where it ends, across every language it passes through, and ask what happens on an error, on a second call, and when the user closes, stops or switches in between.\n\n${kinds.map((kind) => BUGS[kind]).join("\n\n")}`, files),
  };
});

if (!isQuick) {
  units.push({
    name: "rules",
    model: "sonnet",
    prompt: briefed(`Three tasks over the whole change; do each of them.\n\n1. ${RULES}\n\n2. ${REUSE}\n\n3. ${TESTS}`, reviewed),
  });
}

function judged(findings) {
  const numbered = findings.map(
    ({ tier, rule, file, line, issue, scenario, fix, isOld }, at) =>
      `${at + 1}. [${tier}${rule ? `, ${rule}` : ""}${isOld ? ", was there before" : ""}] ${file}:${line}\n   ${issue}\n   Scenario: ${scenario}\n   Fix: ${fix}`,
  );

  return `You check the findings of another reviewer and try to refute each one.

${READ_ONLY}

${LAYOUT}

${diffOf}

${SEVERITY}

For each finding read the code at the place, its callers and whatever would prevent the scenario: an earlier check, a type, a lock, the order of events, a rule in CLAUDE.md or a decision in a spec. isReal is true only when you followed the scenario through the code yourself and it holds. It is false when something prevents it, when no user can get there, or when it is a matter of taste. Then set the tier by what really happens, higher or lower than given. Return one verdict for each number.

${numbered.join("\n\n")}`;
}

log(`${units.length} reviews over ${reviewed.length} files in ${root}`);

const results = await pipeline(
  units,
  ({ name, prompt, model }) => agent(prompt, { label: name, phase: "Review", schema: FINDINGS_SCHEMA, model }),
  async (review, { name }) => {
    if (!review) return null;
    if (review.findings.length === 0) return [];

    const answer = await agent(judged(review.findings), { label: `check ${name} (${review.findings.length})`, phase: "Verify", schema: VERDICTS_SCHEMA, model: "opus" }).catch(() => null);
    const verdicts = new Map((answer ? answer.verdicts : []).map((verdict) => [verdict.index, verdict]));

    return review.findings.map((finding, at) => ({ ...finding, from: name, verdict: verdicts.get(at + 1) }));
  },
);

const failed = units.filter((_, at) => !results[at]).map(({ name }) => name);
const all = results.filter(Boolean).flat();
const unchecked = all.filter(({ verdict }) => !verdict);
const refuted = all.filter(({ verdict }) => verdict && !verdict.isReal).map(({ file, line, issue, verdict }) => ({ file, line, issue, reason: verdict.reason }));

const confirmed = all
  .filter(({ verdict }) => verdict && verdict.isReal)
  .map(({ verdict, ...finding }) => ({ ...finding, tier: verdict.tier, reason: verdict.reason }))
  .sort((one, other) => TIERS.indexOf(one.tier) - TIERS.indexOf(other.tier) || (one.file < other.file ? -1 : 1));

const fresh = confirmed.filter(({ isOld }) => !isOld);
const isToFix = ({ tier, rule }) => tier === "Critical" || tier === "High" || (tier === "Medium" && Boolean(rule));
const counts = Object.fromEntries(TIERS.map((tier) => [tier, fresh.filter((finding) => finding.tier === tier).length]));

log(`${TIERS.map((tier) => `${tier} ${counts[tier]}`).join(", ")}; refuted ${refuted.length}, unchecked ${unchecked.length}${failed.length > 0 ? `; NOT REVIEWED: ${failed.join(", ")}` : ""}`);

return {
  ...nothing,
  counts,
  fix: fresh.filter(isToFix),
  optional: fresh.filter((finding) => !isToFix(finding)),
  old: confirmed.filter(({ isOld }) => isOld),
  unchecked,
  refuted,
  failed,
};
