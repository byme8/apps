export const meta = {
  name: "planreview",
  description: "Read-only review of a plan: fails on any mention of tests or suites, then checks claims and gaps against spec and code",
  whenToUse:
    'Before code is written from a plan, when the user or a skill asks for a plan review. It takes three agents at most and builds, runs and changes nothing. {plan: "/abs/specs/pins/plans/02-notes.md"} is required, or a list of paths, for example the plan and the brief of the thread that will build it. {folder: "/abs/worktrees/pins"} names the worktree whose code the plan is about. {wordsOnly: true} looks only for tests, suites and needless process. passes is true only when nothing blocks and every check has answered.',
  phases: [
    { title: "Review", detail: "forbidden words and process; claims and gaps against spec and code" },
    { title: "Verify", detail: "one skeptic tries to refute the findings about claims and gaps" },
  ],
};

const input = typeof args === "string" && args.trim().startsWith("{") ? JSON.parse(args) : args;
const options = input && typeof input === "object" ? input : { plan: input };
const plans = [options.plan || []].flat();
const folder = options.folder || "";

if (plans.length === 0) throw new Error('pass the plan: {plan: "/abs/path/to/plan.md"}');

const TEST_WORDS = "(^|[^a-z])(tests?|tested|testing|testplan|suites?|e2e|vitest|nextest|playwright)([^a-z]|$)";
const SUITE_OF_APPS = /\b(nobs|app) suite\b|\bsuite('s)? (theme|appearance|of apps)\b/gi;

const READ_ONLY = `This is a read-only review. Change no file. Read with Read, Grep, Glob and with git diff, git show, git log, grep, rg, ls, wc and cat in Bash. Start nothing else: no build, no tests, no app, no probe, no background process, no sub-agent. A claim is settled by reading the code.`;

const planned = `The plan:\n${plans.map((path) => `- ${path}`).join("\n")}`;
const where = folder ? `The code it is about is in ${folder}. Read the code only there: other worktrees hold other versions of the same files.` : "The code it is about is in the current folder.";

const WORDS_SCHEMA = {
  type: "object",
  additionalProperties: false,
  required: ["count", "hits", "others"],
  properties: {
    count: { type: "integer", description: "the number that command 2 printed" },
    hits: {
      type: "array",
      description: "every line that command 1 printed",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["file", "line", "text"],
        properties: { file: { type: "string" }, line: { type: "integer" }, text: { type: "string", description: "the line, word for word" } },
      },
    },
    others: {
      type: "array",
      description: "what the second task found",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["file", "line", "text", "kind", "why"],
        properties: {
          file: { type: "string" },
          line: { type: "integer" },
          text: { type: "string", description: "the words of the plan" },
          kind: { type: "string", enum: ["tests", "process"] },
          why: { type: "string", description: "one sentence" },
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
        required: ["weight", "file", "line", "issue", "evidence", "fix"],
        properties: {
          weight: { type: "string", enum: ["blocking", "minor"] },
          file: { type: "string", description: "the file of the plan" },
          line: { type: "integer", description: "the line of the plan, or the one after which something is missing" },
          issue: { type: "string", description: "what is false or missing, and what goes wrong when it is built so" },
          evidence: { type: "string", description: "file:line in the code, or the rule or decision of the spec" },
          fix: { type: "string", description: "the words the plan should have instead; never a test" },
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
        required: ["index", "isReal", "weight", "reason"],
        properties: {
          index: { type: "integer", description: "number of the finding in the prompt" },
          isReal: { type: "boolean" },
          weight: { type: "string", enum: ["blocking", "minor"], description: "your own weight, also when it is the same" },
          reason: { type: "string", description: "what you read that decides it, with file:line" },
        },
      },
    },
  },
};

const files = plans.map((path) => `'${path}'`).join(" ");

const WORDS = `You check the words of a plan. The user's order: a plan does not mention running tests, writing tests or executing full suites. Tests come only after the user has seen the work and said "keep", and a plan is what comes before.

${READ_ONLY}

${planned}

First task. Run these two commands exactly as they stand:
1. grep -HniE '${TEST_WORDS}' ${files}
2. cat ${files} | grep -ciE '${TEST_WORDS}'
Return every line of the first as a hit and the number of the second as count. Leave none out and do not judge them: also a line that says "no tests", names a folder of tests or quotes a rule is a hit.

Second task. Read the plan whole and return under others what those commands cannot see:
- kind "tests": the same thing in other words, for example "run everything once at the end", "cover it with cases", "the UI checks", a file below tools/checks/, a name such as runTests
- kind "process": work before the user has seen the result that is not needed to show it: a code review, lint or build-check, documentation (docs/ui-ux.md is allowed), a probe for something that the demo shows, reproducing a failure whose cause is known, looking for the cause of a check that failed once, artificial load on the machine, several threads for one small feature, a step without an end
Building, starting the app with the fake agent, a demo and pictures of it are wanted: never return these. Nothing found is a good result.`;

const CLAIMS = `You review a plan before code is written from it.

${READ_ONLY}

${planned}

${where}

If the plan lies in specs/<name>/plans/, read spec.md of that spec and the stage file with the same number first. The Goal, the Concept rules and the decisions marked "user" bind; the rest yields to what the code shows. Then read the plan and the code it names, in large parallel batches.

Report:
- a false claim: a file, symbol, signature, behaviour or limit that the code does not have as the plan says
- a gap: something the stage asks for that no step brings, a caller or a second place that must change too, a state or failure that a user will meet and the plan does not decide
- a broken rule of CLAUDE.md, for example a stored type without a higher version and a reader for the older one, an agent named outside server/src/providers/, a hand edit of a generated file, a component built in an app that the kit has
- a user decision that is narrowed, postponed or made optional
- more than was asked for: a step, option or abstraction that the stage does not need, and a much shorter way where there is one
- the wrong order: what the user can see and judge does not come first

blocking: built as written, the result would be wrong, lose data, break a rule or miss something the user asked for. A false claim is always blocking. minor: everything else worth a line.
Do not ask for tests, probes, proofs, more documents or a longer plan, and do not report their absence. Do not report taste. No findings is a good result; do not invent any.`;

function judged(findings) {
  const numbered = findings.map(({ weight, file, line, issue, evidence, fix }, at) => `${at + 1}. [${weight}] ${file}:${line}\n   ${issue}\n   Evidence: ${evidence}\n   Fix: ${fix}`);

  return `You check the findings of another reviewer about a plan and try to refute each one.

${READ_ONLY}

${planned}

${where}

Read the plan, the spec it belongs to and the code at each place. isReal is true only when you saw it yourself: the code differs from the claim, or nothing in the plan, the spec or the present code covers the gap. It is false when another step covers it, when no user can get there, when it is taste, or when the fix is to add a test or more process. Then set the weight: blocking only when the result built from the plan would be wrong, lose data, break a rule or miss something the user asked for. Return one verdict for each number.

${numbered.join("\n\n")}`;
}

async function claimsChecked() {
  const review = await agent(CLAIMS, { label: "claims and gaps", phase: "Review", schema: FINDINGS_SCHEMA, model: "opus" });

  if (!review) return null;
  if (review.findings.length === 0) return [];

  const answer = await agent(judged(review.findings), { label: `check ${review.findings.length} findings`, phase: "Verify", schema: VERDICTS_SCHEMA, model: "opus" }).catch(() => null);
  const verdicts = new Map((answer ? answer.verdicts : []).map((verdict) => [verdict.index, verdict]));

  return review.findings.map((finding, at) => ({ ...finding, verdict: verdicts.get(at + 1) }));
}

const [words, claims] = await parallel([
  () => agent(WORDS, { label: "no tests, no suites", phase: "Review", schema: WORDS_SCHEMA, model: "sonnet" }),
  () => (options.wordsOnly ? [] : claimsChecked()),
]);

const failed = [];

if (!words) failed.push("tests and suites");
else if (words.hits.length !== words.count) failed.push(`tests and suites: grep counts ${words.count} lines, ${words.hits.length} were returned`);
if (!claims) failed.push("claims and gaps");

const isTestWord = new RegExp(TEST_WORDS, "i");
const { hits, others } = words || { hits: [], others: [] };
const found = hits.filter(({ text }) => isTestWord.test(text.replace(SUITE_OF_APPS, "")));
const isKnown = ({ file, line }) => hits.some((hit) => hit.file === file && hit.line === line);
const tests = [...found, ...others.filter((other) => other.kind === "tests" && !isKnown(other))];
const process = others.filter(({ kind }) => kind === "process");

const all = claims || [];
const unchecked = all.filter(({ verdict }) => !verdict);
const refuted = all.filter(({ verdict }) => verdict && !verdict.isReal).map(({ file, line, issue, verdict }) => ({ file, line, issue, reason: verdict.reason }));
const real = all.filter(({ verdict }) => verdict && verdict.isReal).map(({ verdict, ...finding }) => ({ ...finding, weight: verdict.weight, reason: verdict.reason }));
const blocking = real.filter(({ weight }) => weight === "blocking");
const minor = real.filter(({ weight }) => weight === "minor");
const passes = [failed, tests, process, blocking, unchecked].every((list) => list.length === 0);

log(`${passes ? "The plan passes" : "THE PLAN DOES NOT PASS"}: tests and suites ${tests.length}, needless process ${process.length}, blocking ${blocking.length}, minor ${minor.length}, refuted ${refuted.length}, unchecked ${unchecked.length}${failed.length > 0 ? `; NOT CHECKED: ${failed.join("; ")}` : ""}`);
for (const { file, line, text } of tests) log(`Remove: ${file.split("/").pop()}:${line} ${text.trim().slice(0, 140)}`);

return { passes, tests, process, blocking, minor, unchecked, refuted, failed };
