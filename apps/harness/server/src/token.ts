import type { Readable } from "node:stream";

export function readToken(input: Readable): Promise<string> {
  input.setEncoding("utf8");

  return new Promise((resolve) => {
    let typed = "";
    let waiting = true;

    input.on("data", (text: string) => {
      if (!waiting) {
        return;
      }

      typed += text;

      const end = typed.indexOf("\n");

      if (end < 0) {
        return;
      }

      const token = typed.slice(0, end).trim();

      waiting = false;
      typed = "";
      resolve(token);
    });
  });
}
