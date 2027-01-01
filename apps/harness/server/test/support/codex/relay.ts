import { connect } from "node:net";

const VERSION_FLAG = "--version";

export type Order =
  { line: string } | { bytes: string } | { complaint: string } | { stay: true } | { exit: number };

export type Told = { pid: number; args: string[] } | { line: string } | { closed: true };

function linesOf(told: (line: string) => void): (text: string) => void {
  let rest = "";

  return (text) => {
    const lines = (rest + text).split("\n");

    rest = lines.pop() ?? "";
    lines.filter(Boolean).forEach(told);
  };
}

let stays = false;

function obey(order: Order): void {
  if ("line" in order) {
    process.stdout.write(`${order.line}\n`);
  } else if ("bytes" in order) {
    process.stdout.write(Buffer.from(order.bytes, "base64"));
  } else if ("complaint" in order) {
    process.stderr.write(order.complaint);
  } else if ("stay" in order) {
    stays = true;
  } else {
    process.exit(order.exit);
  }
}

export function play(version: string, socket: string): void {
  if (process.argv.includes(VERSION_FLAG)) {
    process.stdout.write(`${version}\n`);

    return;
  }

  setInterval(() => undefined, 60_000);

  const test = connect(socket);
  const tell = (told: Told) => test.write(`${JSON.stringify(told)}\n`);

  tell({ pid: process.pid, args: process.argv.slice(2) });

  test.setEncoding("utf8").on(
    "data",
    linesOf((line) => obey(JSON.parse(line) as Order)),
  );

  test.on("close", () => process.exit(0));
  test.on("error", () => process.exit(0));

  process.stdin.setEncoding("utf8").on(
    "data",
    linesOf((line) => tell({ line })),
  );

  process.stdin.on("end", () => {
    tell({ closed: true });

    if (!stays) {
      test.end();
    }
  });
}
