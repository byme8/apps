import { command, edit, failing, plain, read } from "../../script/cards";
import type { Card, Step } from "../../script/step";
import { ask, say, think, use, wait } from "../../script/steps";
import { dedentFile } from "../../script/text";

const READ_APART_MS = 1_500;

const TABLE = dedentFile(`
  pub struct Table {
      pub columns: Vec<String>,
      pub rows: Vec<Vec<String>>,
  }
`);

const COLUMNS = dedentFile(`
  pub const COLUMNS: [&str; 4] = ["name", "count", "price", "total"];
`);

const EXPORTER_SOURCE = dedentFile(`
  pub fn export(table: &Table) -> String {
      table.rows.iter().map(|row| row.join(",")).collect()
  }
`);

const ROWS = dedentFile(`
  pub fn line(row: &[String]) -> String {
      row.join(",")
  }
`);

function search(words: string, found: string): Card {
  const title = `Search for \u201C${words}\u201D`;

  return plain({ kind: "search", title, fields: { pattern: words } }, found);
}

function unfinished(card: Card): Step {
  return { do: "acts", acts: [{ do: "tool", tool: card, finish: "later" }] };
}

function testCommand(output: string): Card {
  return command("cargo test exporter", "Run the tests of the exporter", output);
}

export const COUNTS_PROMPT = "Count the columns of the table and say which they are.";

export const COUNTS_WORK: Step[] = [
  use(read("src/table.rs", TABLE)),
  use(read("src/columns.rs", COLUMNS)),
  say("The table has four columns: name, count, price and total."),
];

export const TESTS_PROMPT = "Run the tests of the exporter and report what fails.";

export const TESTS_WORK: Step[] = [
  use(failing(testCommand("error: could not compile `exporter` due to 1 previous error"))),
  say("The tests did not start: the exporter does not compile."),
];

export const NOTES_PROMPT = "Write the notes of the release from the change log.";

export const NOTES_WORK: Step[] = [
  say("I read the change log first."),
  unfinished(read("CHANGELOG.md", "## Unreleased\n")),
];

export const EXPORTER_PROMPT =
  "Find the exporter. Say where it is and how it writes a row, and fix what you find wrong.";

export const EXPORTER_WORK: Step[] = [
  think("The exporter is likely a function with export in its name. I search for it."),
  use(search("export", "src/exporter.rs:1: pub fn export(table: &Table) -> String {")),
  use(search("join", 'src/exporter.rs:2: table.rows.iter().map(|row| row.join(","))')),
  use(search("Table", "src/table.rs:1: pub struct Table {")),
  use(read("src/exporter.rs", EXPORTER_SOURCE)),
  say(`
    The exporter joins the rows without a line break:

    \`\`\`rust
    table.rows.iter().map(|row| row.join(",")).collect()
    \`\`\`
  `),
  use(
    edit(
      "src/exporter.rs",
      '    table.rows.iter().map(|row| row.join(",")).collect()\n',
      '    table.rows.iter().map(|row| row.join(",") + "\\n").collect()\n',
    ),
  ),
];

export const EXPORTER_UNFINISHED: Step = unfinished(testCommand(""));

export const EXPORTER_READS_ON: Step[] = [
  wait(READ_APART_MS),
  use(read("src/exporter/rows.rs", ROWS)),
];

export const EXPORTER_REPORTS: Step[] = [
  wait(READ_APART_MS),
  use(read("src/exporter/mod.rs", "pub mod rows;\n")),
  say(`
    I found the exporter.

    | File | What it does |
    | --- | --- |
    | src/exporter.rs | Writes the whole table |
    | src/exporter/rows.rs | Writes one row |
  `),
];

export const EXPORTER_ASKS: Step[] = [
  use(read("src/exporter.rs", EXPORTER_SOURCE)),
  ask(testCommand("running 2 tests\ntest result: ok. 2 passed; 0 failed"), {
    yes: [say("Both tests of the exporter pass.")],
    no: [say("All right, I leave the tests.")],
  }),
];
