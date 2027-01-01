export class Lines {
  private parts: string[] = [];

  constructor(private readonly told: (line: string) => void) {}

  readonly add = (text: string): void => {
    const [first = "", ...others] = text.split("\n");

    this.parts.push(first);

    for (const next of others) {
      const line = this.parts.join("");

      this.parts = [next];

      if (line.trim()) {
        this.told(line);
      }
    }
  };
}
