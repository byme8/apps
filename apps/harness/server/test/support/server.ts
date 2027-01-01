import { type ChildProcess, spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { fileURLToPath } from "node:url";

const ENTRY = fileURLToPath(new URL("../../src/main.ts", import.meta.url));
const START_LIMIT_MS = 15_000;
const EXIT_LIMIT_MS = 5_000;

export type Running = {
  port: number;
  token: string;
  pid: number;
  logs: string[];
  stop(): Promise<void>;
};

function lineOf(child: ChildProcess): Promise<string> {
  return new Promise((resolve, reject) => {
    let heard = "";

    const timer = setTimeout(
      () => reject(new Error("The server printed no port.")),
      START_LIMIT_MS,
    );

    child.once("exit", () => reject(new Error("The server ended before it printed a port.")));

    child.stdout?.on("data", (chunk: Buffer) => {
      heard += chunk.toString();

      if (heard.includes("\n")) {
        clearTimeout(timer);
        resolve(heard.split("\n")[0] ?? "");
      }
    });
  });
}

function exited(child: ChildProcess): Promise<void> {
  return new Promise((resolve) => {
    if (child.exitCode !== null || child.signalCode !== null) {
      resolve();

      return;
    }

    child.once("exit", () => resolve());
  });
}

async function endOf(child: ChildProcess): Promise<void> {
  child.stdin?.end();

  const timer = setTimeout(() => child.kill("SIGKILL"), EXIT_LIMIT_MS);

  await exited(child);
  clearTimeout(timer);
}

export async function startServer(
  args: string[],
  more: Record<string, string> = {},
): Promise<Running> {
  const token = randomBytes(24).toString("hex");
  const played = { HARNESS_FAKE_SPEED: "fast", HARNESS_FAKE_SECOND: "none" };
  const env = { ...process.env, ...played, ...more };
  const child = spawn(process.execPath, [ENTRY, ...args], { env, stdio: ["pipe", "pipe", "pipe"] });
  const logs: string[] = [];

  child.stderr?.on("data", (chunk: Buffer) => logs.push(chunk.toString()));
  child.stdin?.write(`${token}\n`);

  try {
    const line = await lineOf(child);
    const { port } = JSON.parse(line) as { port: number };

    logs.push(line);

    return { port, token, pid: child.pid ?? 0, logs, stop: () => endOf(child) };
  } catch (error) {
    await endOf(child);

    throw error;
  }
}
