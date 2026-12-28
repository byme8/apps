import { startTransition, useEffect, useMemo, useState } from "react";

import { askForColours } from "./ask";
import { forget, keep, knownOf } from "./known";
import { keptFor, type Span } from "./spans";

export const LONGEST_TEXT = 100_000;

type Wanted = { text: string; language: string };
type Colored = Wanted & { lines: Span[][] };

class Asker {
  private wanted: Wanted | undefined;
  private last: Wanted | undefined;
  private isBusy = false;

  constructor(private readonly heard: (colored: Colored) => void) {}

  want(wanted: Wanted): void {
    this.wanted = wanted;
    this.next();
  }

  private next(): void {
    const { wanted } = this;

    if (this.isBusy || !wanted) {
      return;
    }

    this.wanted = undefined;
    this.isBusy = true;

    askForColours(wanted.text, wanted.language, (lines) => {
      this.isBusy = false;

      if (lines) {
        this.take({ ...wanted, lines });
      }

      this.next();
    });
  }

  private take(colored: Colored): void {
    if (this.last && colored.text.startsWith(this.last.text)) {
      forget(this.last.text, this.last.language);
    }

    this.last = colored;
    keep(colored.text, colored.language, colored.lines);
    this.heard(colored);
  }
}

export function useColoured(text: string, language?: string): (Span[] | undefined)[] | undefined {
  const [last, setLast] = useState<Colored>();
  const [asker] = useState(() => new Asker((found) => startTransition(() => setLast(found))));
  const wanted = text.length <= LONGEST_TEXT ? language : undefined;

  useEffect(() => {
    if (wanted !== undefined && !knownOf(text, wanted)) {
      asker.want({ text, language: wanted });
    }
  }, [asker, text, wanted]);

  return useMemo(() => {
    if (wanted === undefined) {
      return undefined;
    }

    const isOfNow = last?.language === wanted;

    return knownOf(text, wanted) ?? (isOfNow ? keptFor(text, last.text, last.lines) : undefined);
  }, [last, text, wanted]);
}
