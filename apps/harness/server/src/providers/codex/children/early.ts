type Notice = { method: string; params: unknown };

const MOST_THREADS = 16;
const MOST_NOTICES = 64;
const PART = /delta$/i;

export class Early {
  private readonly kept = new Map<string, Notice[]>();

  keep(thread: string, notice: Notice): void {
    if (PART.test(notice.method)) {
      return;
    }

    const notices = this.kept.get(thread) ?? [];

    this.kept.delete(thread);
    this.kept.set(thread, [...notices, notice].slice(-MOST_NOTICES));

    for (const oldest of this.kept.keys()) {
      if (this.kept.size <= MOST_THREADS) {
        break;
      }

      this.kept.delete(oldest);
    }
  }

  take(thread: string): Notice[] {
    const notices = this.kept.get(thread) ?? [];

    this.kept.delete(thread);

    return notices;
  }
}
