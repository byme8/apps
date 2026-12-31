import { choices } from "./expanding";
import type { Told } from "./reading";
import type { Plain } from "./shell";
import type { Word } from "./text/words";

interface Tool {
  letters: string;
  names: string[];
  quiet: string[];
  patterns: string[];
}

interface Search {
  options: { name: string; value?: Word }[];
  paths: Word[];
}

const listed = (words: string) => words.split(" ");

const RG_NAMES =
  "after-context before-context color colors context context-separator dfa-size-limit encoding " +
  "engine field-context-separator field-match-separator file generate glob hostname-bin " +
  "hyperlink-format iglob ignore-file max-columns max-count max-depth maxdepth max-filesize " +
  "path-separator pre pre-glob regex-size-limit regexp replace sort sortr threads type type-add " +
  "type-clear type-not";

const GREP_NAMES =
  "after-context before-context context regexp file max-count label binary-files directories " +
  "devices include exclude exclude-from exclude-dir group-separator max-depth threads";

const COUNTS = "c l count files-with-matches count-matches";

const RG: Tool = {
  letters: "ABCEMTdefgjmrt",
  names: listed(RG_NAMES),
  quiet: listed(`${COUNTS} q quiet files-without-match`),
  patterns: listed("e f regexp file files"),
};

const GREP: Tool = {
  letters: "ABCDdefm",
  names: listed(GREP_NAMES),
  quiet: listed(`${COUNTS} q L quiet silent files-without-match name-only`),
  patterns: listed("e f regexp file"),
};

const GIT: Tool = { ...GREP, letters: "ABCefm" };

const AG: Tool = {
  letters: "ABCGgmpW",
  names: listed("after before context depth file-search-regex ignore ignore-dir"),
  quiet: listed(`${COUNTS} L g files-without-matches`),
  patterns: ["g"],
};

const ACK: Tool = {
  letters: "ABCm",
  names: listed("after-context before-context context match max-count type ignore-dir pager"),
  quiet: listed(`${COUNTS} L f g files-without-matches`),
  patterns: ["f", "match"],
};

const TOOLS = new Map<string, Tool>([
  ...listed("grep egrep fgrep ggrep").map((name) => [name, GREP] as const),
  ["rg", RG],
  ["git", GIT],
  ["ag", AG],
  ["ack", ACK],
]);

const NOT_INDEXED = new Set(
  listed(
    "md markdown mdx txt rst json jsonl json5 yaml yml toml lock xml svg html htm css scss sass " +
      "less csv tsv sql log sh bash fish zsh py go java kt swift c h cpp hpp cs js jsx mjs cjs " +
      "rb php lua proto graphql ini cfg conf env",
  ),
);

const OTHER_TYPES = new Set(
  listed(
    "md markdown txt rst json jsonl yaml toml lock xml svg html css sass less csv sql log sh " +
      "fish py python go java kotlin swift c cpp cs csharp js ruby php lua protobuf graphql",
  ),
);

const HERE: Word = { text: ".", computed: false };
const HIDDEN_TOO = /^(?:[gu.]|i?glob|hidden|no-ignore.*|unrestricted)$/;
const RECURSIVE = /^(?:[rR]|(?:dereference-)?recursive)$/;

export const isSearch = (name: string) => name !== "git" && TOOLS.has(name);

function optionIn(text: string, { letters, names }: Tool) {
  const [, long, value] = /^--([\w-]+)(?:=([\s\S]*))?$/.exec(text) ?? [];

  if (long !== undefined) {
    return { flags: [], valued: long, value, isOpen: value === undefined && names.includes(long) };
  }

  const at = [...text].findIndex((letter, place) => place > 0 && letters.includes(letter));
  const flags = [...text.slice(1, at < 0 ? undefined : at)];
  const joined = at < 0 ? undefined : text.slice(at + 1) || undefined;

  return { flags, valued: text[at], value: joined, isOpen: at > 0 && joined === undefined };
}

function parsed({ name, args }: Plain): Search {
  const tool = TOOLS.get(name)!;
  const options: Search["options"] = [];
  const operands: Word[] = [];

  for (let i = 0; i < args.length; i++) {
    const { text, computed } = args[i]!;

    if (text === "--") {
      operands.push(...args.slice(i + 1));
      break;
    }

    if (!/^-./.test(text)) {
      operands.push(args[i]!);
      continue;
    }

    const { flags, valued, value, isOpen } = optionIn(text, tool);
    const given = isOpen ? args[++i] : value !== undefined && { text: value, computed };

    options.push(...flags.map((flag) => ({ name: flag })));

    if (valued !== undefined) {
      options.push({ name: valued, ...(given ? { value: given } : {}) });
    }
  }

  const hasPattern = options.some((option) => tool.patterns.includes(option.name));

  return { options, paths: hasPattern ? operands : operands.slice(1) };
}

function leavesOut({ text, computed }: Word): boolean {
  if (computed && /[$\0]/.test(text)) {
    return false;
  }

  return choices(text.replace(/^=/, "")).every((glob) => {
    const ending = /\.(\w+)$/.exec(glob)?.[1]?.toLowerCase();

    return ending !== undefined && NOT_INDEXED.has(ending) && !/[{}!]/.test(glob);
  });
}

function skipsIndexed(name: string, options: Search["options"]): boolean {
  const valuesOf = (...names: string[]) =>
    options.flatMap((option) => (names.includes(option.name) && option.value) || []);

  if (name === "rg") {
    const globs = valuesOf("g", "glob", "iglob").filter(({ text }) => !/^=?!/.test(text));
    const types = valuesOf("t", "type");

    if (valuesOf("type-add", "type-clear").length) {
      return false;
    }

    if (globs.length) {
      return globs.every(leavesOut);
    }

    return types.length > 0 && types.every(({ text }) => OTHER_TYPES.has(text.replace(/^=/, "")));
  }

  const included = valuesOf("include");
  const isGrep = TOOLS.get(name) === GREP;

  return (
    isGrep &&
    included.length > 0 &&
    !valuesOf("exclude", "exclude-from").length &&
    included.every(leavesOut)
  );
}

export function searchedPaths(command: Plain): Word[] {
  return parsed(command).paths;
}

export function searched(command: Plain, readsPipe: boolean): Told[] {
  const { name } = command;
  const tool = TOOLS.get(name)!;
  const { options, paths } = parsed(command);
  const has = (flag: RegExp) => options.some((option) => flag.test(option.name));
  const isRg = name === "rg";

  if (isRg && has(/^(?:files|type-list)$/)) {
    return [];
  }

  const recurses = options.some(
    (option) => /^(?:d|directories)$/.test(option.name) && option.value?.text === "recurse",
  );

  const isRecursive = tool !== GREP || has(RECURSIVE) || recurses;
  const isQuiet = options.some((option) => tool.quiet.includes(option.name));
  const quiet = isQuiet ? { onlyForbidden: true } : {};

  if (!paths.length && (!isRecursive || (readsPipe && tool !== GREP))) {
    return [{ aim: "print", named: [], ...quiet }];
  }

  const named = paths.length ? paths : [HERE];
  const deep = { isDeep: true, skipsHidden: isRg && !has(HIDDEN_TOO) };
  const filtered = skipsIndexed(name, options) ? { onlyForbidden: true } : {};

  return [
    { aim: "print", named, ...quiet },
    ...(isRecursive ? [{ aim: "search" as const, named, ...deep, ...quiet, ...filtered }] : []),
  ];
}
