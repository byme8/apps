const SHORT: Record<number, number> = { 1000: 60, 5000: 60 };
const SPEED = 20;

delete process.env.BUN_OPTIONS;

const { setTimeout: later } = globalThis;
const { now } = Date;
const start = now();

globalThis.setTimeout = ((run: (...given: unknown[]) => void, ms = 0, ...given: unknown[]) => {
  return later(run, SHORT[ms] ?? ms, ...given);
}) as unknown as typeof setTimeout;

Date.now = () => start + (now() - start) * SPEED;
