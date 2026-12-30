import { onPath, plain } from "../../script/cards";
import type { Scenario } from "../../script/step";
import { editFile, readFile, say, use, write } from "../../script/steps";
import { FIXED_LIST, LIST, NOTES } from "../tools/files";

const FOLDER = "file-demo";
const LIST_PATH = `${FOLDER}/src/list.rs`;
const NOTES_PATH = `${FOLDER}/list.md`;
const TESTS = 60;

function test(at: number): string {
  const height = 10 + at;

  return [
    "",
    "#[test]",
    `fn a_list_of_${at + 1}_rows_ends_at_its_last_row() {`,
    `    let mut list = List::new(rows(${at + 1}), 320.0);`,
    `    list.scroll_by(${height}.0);`,
    `    assert_eq!(list.visible(${height}.0).end, ${at + 1});`,
    "}",
    "",
  ].join("\n");
}

const TESTED = LIST + Array.from({ length: TESTS }, (_, at) => test(at)).join("");

export const files: Scenario = {
  name: "files",
  about: "Writes two files, reads them from the disk and changes one",
  steps: [
    write(LIST_PATH, TESTED),
    write(NOTES_PATH, NOTES),
    say("I read the list first."),
    readFile(LIST_PATH),
    say("Then what is written about it."),
    readFile(NOTES_PATH),
    say("I look for the callers."),
    use(
      onPath(
        plain(
          { kind: "search", title: "Search for resize", fields: { pattern: "resize" } },
          "2 matches",
        ),
        NOTES_PATH,
      ),
    ),
    say("The heights are not measured again, so I change that."),
    editFile(LIST_PATH, (text) => text.replace(LIST, FIXED_LIST)),
    say("The list measures its rows again when its width changes."),
  ],
};
