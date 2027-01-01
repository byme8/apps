const LONGEST_MS = 10_000;

export class Waiter {
  private readonly checks = new Set<() => void>();
  private readonly timers = new Set<NodeJS.Timeout>();

  readonly look = (): void => {
    for (const check of [...this.checks]) {
      check();
    }
  };

  end(): void {
    this.checks.clear();
    this.timers.forEach((timer) => clearTimeout(timer));
  }

  until<Found>(what: string, look: () => Found | undefined): Promise<Found> {
    return new Promise((resolve, reject) => {
      const check = () => {
        const found = look();

        if (found !== undefined) {
          clearTimeout(timer);
          this.checks.delete(check);
          resolve(found);
        }
      };

      const timer = setTimeout(() => {
        this.checks.delete(check);
        reject(new Error(`This did not happen: ${what}.`));
      }, LONGEST_MS);

      this.timers.add(timer);
      this.checks.add(check);
      check();
    });
  }
}
