type Waiting = { start: string; found: (line: string) => void; failed: (error: Error) => void };

type Hear = (start: string, longest?: number) => Promise<string>;

export type Lines = { heard: Hear; hear: Hear };

const LONGEST_MS = 15_000;

function left(start: string): string {
  return `the app left without a line "${start}"`;
}

function takeFrom<One>(all: One[], isMeant: (one: One) => boolean): One | undefined {
  const at = all.findIndex(isMeant);

  return at < 0 ? undefined : all.splice(at, 1)[0];
}

async function eachLine(
  output: ReadableStream<Uint8Array>,
  hear: (line: string) => void,
): Promise<void> {
  const decoder = new TextDecoder();
  let said = "";

  for await (const part of output) {
    const lines = (said + decoder.decode(part, { stream: true })).split("\n");

    said = lines.pop() ?? "";
    lines.forEach(hear);
  }
}

function lineFor(waiting: Waiting[], start: string, longest: number): Promise<string> {
  return new Promise((found, failed) => {
    const one = { start, found, failed };

    waiting.push(one);

    setTimeout(() => {
      takeFrom(waiting, (other) => other === one);
      failed(new Error(`no line "${start}" within ${longest} ms`));
    }, longest).unref();
  });
}

export function readLines(output: ReadableStream<Uint8Array>): Lines {
  const unread: string[] = [];
  const waiting: Waiting[] = [];
  let hasEnded = false;

  const hear = (line: string): void => {
    const one = takeFrom(waiting, ({ start }) => line.startsWith(start));

    if (one) {
      one.found(line);
    } else {
      unread.push(line);
    }
  };

  void eachLine(output, hear).finally(() => {
    hasEnded = true;
    waiting.splice(0).forEach(({ start, failed }) => failed(new Error(left(start))));
  });

  const heard: Hear = async (start, longest = LONGEST_MS) => {
    const line = takeFrom(unread, (one) => one.startsWith(start));

    if (line === undefined && hasEnded) {
      throw new Error(left(start));
    }

    return line ?? lineFor(waiting, start, longest);
  };

  return {
    heard,
    hear: async (start, longest) => (await heard(start, longest)).slice(start.length).trim(),
  };
}
