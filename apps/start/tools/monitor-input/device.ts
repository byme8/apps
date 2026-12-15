export type Device = {
  name: string;
  read(): Promise<number | undefined>;
  supported(): Promise<string | undefined>;
  write(value: number): Promise<boolean>;
};

export type Backend = (visit: (devices: Device[]) => Promise<void>) => Promise<void>;

export async function run(cmd: string[]): Promise<{ ok: boolean; out: string }> {
  try {
    const proc = Bun.spawn(cmd, { stdout: "pipe", stderr: "pipe" });
    const out = await new Response(proc.stdout).text();
    return { ok: (await proc.exited) === 0, out };
  } catch {
    throw new Error(`${cmd[0]} is not installed or not on PATH`);
  }
}
