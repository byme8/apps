import { type Backend, run } from "./device";

export function parseDetect(out: string): { display: string; name: string }[] {
  return [...out.matchAll(/^Display (\d+)\s*\n(?:[ \t]+.*\n)*?[ \t]+Monitor:\s*(.*)$/gm)].map(([, display, monitor]) => ({
    display,
    name: monitor.split(":")[1] || monitor,
  }));
}

export const linux: Backend = async (visit) => {
  const detect = await run(["ddcutil", "detect", "--brief"]);
  const devices = parseDetect(detect.out).map(
    ({ display: n, name }) => {
      const display = ["--display", n];
      return {
        name,
        async read() {
          const r = await run(["ddcutil", "getvcp", "60", "--brief", ...display]);
          const hex = r.out.match(/VCP 60 SNC x([0-9a-f]+)/i)?.[1];
          return hex === undefined ? undefined : parseInt(hex, 16);
        },
        async supported() {
          return undefined;
        },
        async write(value: number) {
          return (await run(["ddcutil", "setvcp", "60", String(value), "--noverify", ...display])).ok;
        },
      };
    },
  );
  await visit(devices);
};
