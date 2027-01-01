type Body = (due: (ms: number) => void) => Promise<void>;

export async function withTimers(body: Body): Promise<void> {
  const real = globalThis.setTimeout;
  const set: { run: () => void; ms: number }[] = [];

  globalThis.setTimeout = ((run: () => void, ms: number) => {
    set.push({ run, ms });

    return 0;
  }) as unknown as typeof setTimeout;

  try {
    await body((wanted) => {
      for (const { run } of set.filter(({ ms }) => ms === wanted)) {
        run();
      }
    });
  } finally {
    globalThis.setTimeout = real;
  }
}
