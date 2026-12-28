import { getSessionInfo } from "@anthropic-ai/claude-agent-sdk";

import type { Sink } from "../provider";

const READ_AGAIN_MS = 5_000;

export class Title {
  private shown = "";
  private again: NodeJS.Timeout | undefined;
  private isStopped = false;

  constructor(
    private readonly session: () => string,
    private readonly sink: Sink,
  ) {}

  async read(): Promise<void> {
    const session = this.session();
    const info = await getSessionInfo(session).catch(() => undefined);
    const title = info?.summary === info?.firstPrompt ? undefined : info?.summary.trim();
    const isCurrent = !this.isStopped && session === this.session();

    if (title && title !== this.shown && isCurrent) {
      this.shown = title;
      this.sink({ event: "title", data: { title } });
    }
  }

  readSoon(): void {
    void this.read();
    clearTimeout(this.again);

    if (!this.isStopped) {
      this.again = setTimeout(() => void this.read(), READ_AGAIN_MS);
    }
  }

  stop(): void {
    this.isStopped = true;
    clearTimeout(this.again);
  }
}
