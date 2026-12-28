const TITLE_CHARS = 60;

export function titleFrom(text: string): string {
  const line = text.trim().split("\n")[0]?.trim() ?? "";
  const cut = line.length > TITLE_CHARS ? `${line.slice(0, TITLE_CHARS).trimEnd()}\u2026` : line;

  return cut.charAt(0).toUpperCase() + cut.slice(1);
}

export class Titling {
  private first: string | undefined;
  private isSent = false;

  noteFirst(text: string): void {
    this.first ??= text;
  }

  due(): string | undefined {
    const title = this.first === undefined ? "" : titleFrom(this.first);

    if (this.isSent || title === "") {
      return undefined;
    }

    this.isSent = true;

    return title;
  }

  reset(): void {
    this.first = undefined;
    this.isSent = false;
  }
}
