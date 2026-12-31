import type { SymbolChange } from "../../../../symbols";
import { refusedEditCard, symbolEditCard } from "../../script/cards";
import type { Scenario, Step } from "../../script/step";
import { ask, callHarness, say, use } from "../../script/steps";

const FILES = /[^\s`]+\.(?:rs|tsx?|mts|cts)\b/g;
const NAME = /^ *(.+?) · (?:function|method|struct|enum|class) · /m;
const FOLDER = ".";

type Found = { address: string; line: string };

function readFrom(path: string, next: (found: Found) => Step[]): Step {
  return callHarness({ kind: "outline", folder: FOLDER, paths: [path] }, ({ text: outline }) => {
    const name = NAME.exec(outline)?.[1];

    if (name === undefined) {
      return [say(`I found no symbol in ${path}.`)];
    }

    return [
      callHarness(
        { kind: "readSymbol", folder: FOLDER, address: `${path}#${name}` },
        ({ text }) => {
          const [head = "", , line = ""] = text.split("\n");

          return next({ address: head.split(" · ", 1)[0] ?? "", line });
        },
      ),
    ];
  });
}

function noted({ address, line }: Found, note: string): SymbolChange {
  return { kind: "change", address, old: line, new: `// ${note}\n${line}` };
}

function edit(changes: SymbolChange[], yes: Step[]): Step {
  return callHarness(
    { kind: "planEdit", folder: FOLDER, changes },
    ({ text, failed, files = [] }) => {
      if (failed) {
        return [use(refusedEditCard(changes, text)), ...yes];
      }

      return [ask(symbolEditCard(changes, files), { yes })];
    },
  );
}

function editAll(first: string, second: string): Step[] {
  return [
    readFrom(first, (old) => [
      say("First a change in one file."),
      edit(
        [noted(old, "Changed by itself.")],
        [
          readFrom(first, (one) => [
            readFrom(second, (two) => [
              say("Now one change in each of two files."),
              edit(
                [noted(one, "Changed together."), noted(two, "Changed together.")],
                [
                  say("And once more with the first mark, which is old by now."),
                  edit([noted(old, "Too late.")], [say("That was refused, as it should be.")]),
                ],
              ),
            ]),
          ]),
        ],
      ),
    ]),
  ];
}

export const symbolEdit: Scenario = {
  name: "symbol-edit",
  about:
    "Edits a symbol, then symbols in two files at once, then one with an old mark, which is " +
    "refused",
  steps: [
    callHarness({ kind: "outline", folder: FOLDER }, ({ text }) => {
      const [first, second] = text.match(FILES) ?? [];

      return first && second ? editAll(first, second) : [say("I need two source files for this.")];
    }),
  ],
};
