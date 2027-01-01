const WORD = /(?:'[^']*'|"(?:\\[\s\S]|[^"\\])*"|\\[\s\S]|[^\s'"\\])+/g;
const PART = /'([^']*)'|"((?:\\[\s\S]|[^"\\])*)"|\\([\s\S])|([^'"\\]+)/g;
const RUNS_TEXT = /^-l?c$/;
const SHELL = /(?:^|\/)(?:ba|z|da)?sh$/;

function plain(word: string): string {
  const parts = [...word.matchAll(PART)].map(([, single, double, escaped, bare]) => {
    return single ?? double?.replace(/\\([$`"\\])/g, "$1") ?? escaped ?? bare ?? "";
  });

  return parts.join("");
}

export function withoutShell(command: string): string {
  const words = (command.match(WORD) ?? []).map(plain);
  const [shell = "", flag = "", script] = words;
  const isWrapped = words.length === 3 && SHELL.test(shell) && RUNS_TEXT.test(flag);

  return isWrapped && script !== undefined ? script : command;
}
