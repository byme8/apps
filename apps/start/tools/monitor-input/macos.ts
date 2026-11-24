import { type Backend, run } from "./device";

export function parseList(out: string): { display: string; name: string }[] {
  return [...out.matchAll(/^\[(\d+)\]\s*(.*?)(?:\s*\([^)]*\))?(?:\s+-\s+.*)?$/gm)].map(([, display, name]) => ({
    display,
    name,
  }));
}

export const macos: Backend = async (visit) => {
  const list = await run(["m1ddc", "display", "list"]);
  const devices = parseList(list.out).map(({ display: n, name }) => {
    const display = ["display", n];
    return {
      name,
      async read() {
        const r = await run(["m1ddc", ...display, "get", "input"]);
        const value = parseInt(r.out.trim(), 10);
        return r.ok && !Number.isNaN(value) ? value : undefined;
      },
      async supported() {
        return undefined;
      },
      async write(value: number) {
        return (await run(["m1ddc", ...display, "set", "input", String(value)])).ok;
      },
    };
  });
  await visit(devices);
};
