import type { Scenario, Step } from "../../script/step";
import { callHarness, say } from "../../script/steps";

const FILE = /[^\s`]+\.(?:rs|tsx?|mts|cts)\b/;
const NAME = /^ *(.+?) · (?:function|method|struct|enum|impl|class) · /m;
const FOLDER = ".";
const SOME_NAME = "main";

function lookFor(name: string): Step[] {
  return [
    callHarness({ kind: "searchSymbols", folder: FOLDER, query: name }),
    callHarness({ kind: "symbolUses", folder: FOLDER, text: name }),
  ];
}

function shortOf(name: string): string {
  return (name.split("::").at(-1) ?? name).replace(/~\d+$/, "");
}

function outlineFirst(answer: string): Step[] {
  const file = FILE.exec(answer)?.[0];

  if (file === undefined) {
    return [say("I found no source file.")];
  }

  return [
    callHarness({ kind: "outline", folder: FOLDER, paths: [file] }, ({ text }) =>
      readFirst(file, text),
    ),
  ];
}

function readFirst(file: string, answer: string): Step[] {
  const name = NAME.exec(answer)?.[1];

  if (name === undefined) {
    return [say("I found no symbol to read.")];
  }

  return [
    callHarness({ kind: "readSymbol", folder: FOLDER, address: `${file}#${name}` }),
    ...lookFor(shortOf(name)),
  ];
}

export const symbols: Scenario = {
  name: "symbols",
  about:
    "Outlines the folder and its first source file, reads the first symbol of it and looks " +
    "for its name",
  steps: [
    callHarness({ kind: "outline", folder: FOLDER }, ({ text, failed }) =>
      failed ? lookFor(SOME_NAME) : outlineFirst(text),
    ),
  ],
};
