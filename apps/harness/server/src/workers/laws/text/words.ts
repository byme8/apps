import { homedir, tmpdir } from "node:os";

export const SUBSTITUTED = "\0";

const ESCAPED = '$`"\\\n';

export type Word = { text: string; computed: boolean; endsComputed?: boolean };

class WordReader {
  private readonly found: Word[] = [];
  private word: Word | undefined;
  private quote = "";
  private open: { quote: string; isExpansion: boolean }[] = [];
  private dollar = -2;
  private at = 0;

  constructor(private readonly source: string) {}

  words(): Word[] {
    while (this.at < this.source.length) {
      this.step();
    }

    this.end();

    return this.found;
  }

  private step(): void {
    const c = this.source[this.at]!;

    if (!this.quote && " \t\n".includes(c) && !this.open.at(-1)?.isExpansion) {
      this.end();
      this.at++;

      return;
    }

    const isFirst = !this.word;
    const word = (this.word ??= { text: "", computed: false });

    if (this.quote ? c === this.quote : c === "'" || c === '"') {
      this.quote = this.quote ? "" : c;
      this.at++;
    } else if (c === "\\" && this.quote !== "'") {
      const next = this.source[this.at + 1] ?? "";

      word.text += this.quote && !ESCAPED.includes(next) ? c + next : next;
      this.at += 2;
    } else if (!(c === "$" && this.quote !== "'" && this.takePlace(word))) {
      this.take(c, word, isFirst);
    }
  }

  private end(): void {
    if (this.word) {
      this.found.push(this.word);
    }

    this.word = undefined;
    this.open = [];
  }

  private takePlace(word: Word): boolean {
    const known = /^\$(?:(HOME|TMPDIR)\b|\{(HOME|TMPDIR)\})/.exec(this.source.slice(this.at));

    if (!known) {
      return false;
    }

    word.text += (known[1] ?? known[2]) === "HOME" ? homedir() : tmpdir();
    this.at += known[0].length;

    return true;
  }

  private take(c: string, word: Word, isFirst: boolean): void {
    const isVariable = c === "$" && this.quote !== "'";

    if (isVariable || c === SUBSTITUTED || (!this.quote && "*?[{".includes(c))) {
      word.computed = true;
      word.endsComputed = true;
    }

    if (isVariable) {
      this.dollar = this.at;
    }

    this.nest(c, word);

    const isHome = c === "~" && isFirst && /^~(?:[/\s]|$)/.test(this.source.slice(this.at));

    word.text += isHome ? homedir() : c;
    this.at++;
  }

  private nest(c: string, word: Word): void {
    const { quote, open } = this;
    const isExpansion = c === "{" && this.dollar === this.at - 1;

    if (isExpansion || (c === "{" && !quote)) {
      open.push({ quote, isExpansion });
    } else if (c === "}" && open.at(-1)?.quote === quote) {
      open.pop();
    } else if (c === "/" && !open.length) {
      word.endsComputed = false;
    }
  }
}

export function words(part: string): Word[] {
  return new WordReader(part).words();
}
