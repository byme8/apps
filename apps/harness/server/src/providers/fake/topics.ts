export type Entry = { position: number; isUser: boolean; said: string };

export type Known = {
  number: number;
  title: string;
  mention?: string;
  buildsOn?: number[];
  text?: string;
};

type Topic = {
  number: number;
  title: string;
  buildsOn: Set<number>;
  lines: string[];
  last: number;
};

type Segment = { from: number; topic: number };

const UNNAMED = "The conversation";
const NAMED = /^topic:\s*(.+)$/i;
const NAME_END = /\s*(?:[,.;]|\bbuilds on\b)/i;
const BUILDS_ON = /\bbuilds on\s+([^\n,.;]+)/gi;
const REACHES = /up to position (\d+)/;

function reachOf({ mention }: Known): number {
  return Number(REACHES.exec(mention ?? "")?.[1] ?? 0);
}

class Topics {
  private readonly touched = new Map<number, Topic>();
  private readonly all: Known[];

  constructor(known: Known[]) {
    this.all = [...known];
  }

  latest(): Known | undefined {
    return [...this.all].sort((one, other) => reachOf(other) - reachOf(one))[0];
  }

  named(title: string): Known | undefined {
    const wanted = title.trim().toLowerCase();

    return this.all.find((topic) => topic.title.toLowerCase() === wanted);
  }

  open(title: string): Topic {
    let known = this.named(title);

    if (!known) {
      const number = Math.max(0, ...this.all.map((topic) => topic.number)) + 1;

      known = { number, title };
      this.all.push(known);
    }

    return this.take(known);
  }

  take({ number, title, buildsOn, text }: Known): Topic {
    const topic = this.touched.get(number) ?? {
      number,
      title,
      buildsOn: new Set(buildsOn),
      lines: text ? [text] : [],
      last: 0,
    };

    this.touched.set(number, topic);

    return topic;
  }

  answer(): object[] {
    return [...this.touched.values()].map(({ number, title, buildsOn, lines, last }) => ({
      number,
      title,
      mention: `${title}, up to position ${last}.`,
      isFinished: false,
      buildsOn: [...buildsOn],
      text: lines.join("\n") || `${title}: nothing was said by the user.`,
    }));
  }
}

function titleIn(said: string): string | undefined {
  const named = NAMED.exec(said.split("\n")[0] ?? "")?.[1];

  return named?.split(NAME_END)[0]?.trim() || undefined;
}

export function topicsOf(entries: Entry[], known: Known[]): object {
  const topics = new Topics(known);
  const segments: Segment[] = [];
  let current: Topic | undefined;

  for (const { position, isUser, said } of entries) {
    const title = isUser ? titleIn(said) : undefined;
    const before = current;

    if (title) {
      current = topics.open(title);
    } else if (!current) {
      const latest = topics.latest();

      current = latest ? topics.take(latest) : topics.open(UNNAMED);
    }

    if (current !== before && segments.at(-1)?.from !== position) {
      segments.push({ from: position, topic: current.number });
    }

    current.last = position;

    if (isUser) {
      current.lines.push(`[${position}] ${said.split("\n")[0] ?? ""}`);

      for (const [, other = ""] of said.matchAll(BUILDS_ON)) {
        const needed = topics.named(other);

        if (needed && needed.number !== current.number) {
          current.buildsOn.add(needed.number);
        }
      }
    }
  }

  return { segments, topics: topics.answer() };
}
