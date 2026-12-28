import type { FormField, KindForm } from "../../../src/link/types";

const BEFORE = "export function resize(width: number) {\n  view.width = width;\n}";
const AFTER = "export function resize(width: number) {\n  view.width = width;\n  measureRows();\n}";
const CREATED = "export function measureRows() {\n  return rows.map((row) => row.height);\n}";
const THOUGHT = "The heights are measured once. When the width changes, they are too old.";
const GIVEN = '{\n  "day": "Monday"\n}';
const TESTS = "12 pass\n0 fail\nRan 12 tests in 84 ms.";
const LISTS = "# Lists\nEach row is measured once.";
const CHART = '<h1>Build time</h1>\n<canvas id="chart"></canvas>';
const BLOCKED = '<img src="https://example.com/logo.png">\n<p>Asks for a host</p>';

function field(label: string, text: string): FormField {
  return { label, text, isLong: text.includes("\n") || text === THOUGHT };
}

function tool(kind: KindForm["kind"], label: string, fields: FormField[]): KindForm {
  const asks = kind === "edit" || kind === "create" || kind === "command";

  return { kind, label, fields, asks, hasFinish: true };
}

function shown(kind: KindForm["kind"], label: string, fields: FormField[]): KindForm {
  return { kind, label, fields, asks: null, hasFinish: false };
}

export const KINDS: KindForm[] = [
  shown("think", "Think", [field("Thought", THOUGHT)]),
  tool("read", "Read", [field("File", "src/list.ts"), field("What the file says", BEFORE)]),
  tool("edit", "Edit", [
    field("File", "src/list.ts"),
    field("Text before", BEFORE),
    field("Text after", AFTER),
  ]),
  tool("create", "Create", [field("File", "src/measure.ts"), field("Text", CREATED)]),
  tool("command", "Command", [
    field("Command", "bun test"),
    field("Description", "Run the tests"),
    field("Output", TESTS),
  ]),
  tool("search", "Search", [
    field("Search for", "measureRows"),
    field("What was found", "src/list.ts:3\nsrc/measure.ts:1"),
  ]),
  tool("fetch", "Fetch", [
    field("Address", "https://example.com/docs/lists"),
    field("What the page says", LISTS),
  ]),
  tool("other", "Other tool", [
    field("Name", "Check the calendar"),
    field("What it is given", GIVEN),
    field("Output", "Monday\nNothing is planned."),
  ]),
  shown("question", "Question", []),
  shown("plan", "Plan", []),
  shown("page", "Page", [field("Title", "Build time in December"), field("HTML", CHART)]),
  shown("blockedPage", "Blocked page", [field("Title", "Too much"), field("HTML", BLOCKED)]),
  shown("pageFile", "Page from a file", [
    field("Title", "Build time in December"),
    field("File", "build-time"),
    field("HTML", CHART),
  ]),
  shown("changeSource", "Change its source", [field("File", "build-time"), field("HTML", CHART)]),
];
